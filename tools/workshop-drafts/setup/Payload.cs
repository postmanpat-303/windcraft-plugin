using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using Microsoft.Win32.SafeHandles;

namespace WindCraft
{
    internal static class Payload
    {
        const string Version = "1.1.0";
        const string Release = "4ac31c854f8b77155ba3faf8387e856d42002b764b06e570216e436f90c67ee6";
        const int PackageBytes = 89914, LargestEntryBytes = 146972;
        const string Damaged = "The Workshop files in this copy of Setup failed verification. Download Setup again.";
        static readonly Dictionary<string, string> Files = new Dictionary<string, string>(StringComparer.Ordinal)
        {
            { "manifest.json", "11cc60c713cd8efa6173ccf9af0e5338d5457d4ea0c793ac1be69726b9c29255" },
            { "open.js",       "1433c74bcbf60832fc50b4c8c58166225afcacf6bd1ee1698120335b50dd46cd" },
            { "windcraft.js",  "10ba6ff812d7469c39427d634f218fab3b4ff3c9208226fd8162eef6fda3d9e3" },
            { "LICENSE",       "8b85a8f463b104c48db531b51000834d849ce83ba06ca9837d144c660441b473" }
        };

        static string LocalData
        {
            get { return Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData); }
        }

        static string Destination(string root)
        {
            if (String.IsNullOrEmpty(root) || root.Length < 3 || root[1] != ':' || root[2] != '\\')
                throw new IOException("Setup could not find your local application data folder.");
            return Path.Combine(Path.GetFullPath(root), "WindCraft", "Workshop drafts", Version);
        }

        internal static string Target { get { return Destination(LocalData); } }
        internal static bool IsReady() { return IsReady(LocalData); }
        internal static string Install()
        {
            using (var stream = typeof(Payload).Assembly.GetManifestResourceStream("Workshop.zip"))
                return Install(LocalData, stream);
        }

        static string Hash(Stream stream)
        {
            using (var sha = SHA256.Create())
                return BitConverter.ToString(sha.ComputeHash(stream)).Replace("-", "").ToLowerInvariant();
        }

        static IOException Conflict(string path)
        {
            return new IOException("Setup found different files or a link here.\r\n\r\n" + path +
                "\r\n\r\nNothing was replaced. Check the item and move it somewhere safe before trying again.");
        }

        // Pin each directory while opening its children. OPEN_REPARSE_POINT opens a
        // link itself, even when dangling. Ordinary .NET file attributes alone do
        // not identify NTFS hard links, so check the opened file's link count too.
        [StructLayout(LayoutKind.Sequential)]
        struct HandleInfo
        {
            internal FileAttributes Attributes;
            internal System.Runtime.InteropServices.ComTypes.FILETIME Created, Accessed, Written;
            internal uint Volume, HighSize, LowSize, Links, HighIndex, LowIndex;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern SafeFileHandle CreateFile(string path, uint access, FileShare share,
            IntPtr security, FileMode mode, uint flags, IntPtr template);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool GetFileInformationByHandle(SafeFileHandle file, out HandleInfo info);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern bool CreateDirectory(string path, IntPtr security);

        static IOException AccessError(string path, int code)
        {
            return new IOException("Setup could not access this location.\r\n\r\n" + path +
                "\r\n\r\n" + new Win32Exception(code).Message);
        }

        static SafeFileHandle Open(string path, bool directory, bool create = false)
        {
            const uint ReadAttributes = 0x80, Read = 0x80000000, NoFollow = 0x00200000, DirectoryHandle = 0x02000000;
            var handle = CreateFile(path, directory ? ReadAttributes : Read,
                directory ? FileShare.ReadWrite : FileShare.Read, IntPtr.Zero, FileMode.Open,
                NoFollow | DirectoryHandle, IntPtr.Zero);
            if (handle.IsInvalid) {
                int error = Marshal.GetLastWin32Error();
                handle.Dispose();
                if (error != 2 && error != 3) throw AccessError(path, error);
                if (!create) return null;
                if (!CreateDirectory(path, IntPtr.Zero)) {
                    error = Marshal.GetLastWin32Error();
                    if (error != 183) throw AccessError(path, error); // Another setup may have won.
                }
                var created = Open(path, true);
                if (created == null) throw AccessError(path, 3);
                return created;
            }
            HandleInfo info;
            if (!GetFileInformationByHandle(handle, out info)) {
                int error = Marshal.GetLastWin32Error();
                handle.Dispose();
                throw AccessError(path, error);
            }
            if ((info.Attributes & FileAttributes.ReparsePoint) != 0 ||
                ((info.Attributes & FileAttributes.Directory) != 0) != directory ||
                (!directory && info.Links != 1)) {
                handle.Dispose();
                throw Conflict(path);
            }
            return handle;
        }

        static bool Matches(string path, string digest)
        {
            using (var handle = Open(path, false)) {
                if (handle == null) return false;
                using (var file = new FileStream(handle, FileAccess.Read))
                    return file.Length <= LargestEntryBytes && Hash(file) == digest;
            }
        }

        static bool Verified(string folder)
        {
            using (var handle = Open(folder, true)) {
                if (handle == null) return false;
                var remaining = new HashSet<string>(Files.Keys, StringComparer.Ordinal);
                foreach (string path in Directory.EnumerateFileSystemEntries(folder)) {
                    string name = Path.GetFileName(path);
                    if (!remaining.Remove(name) || !Matches(path, Files[name])) throw Conflict(folder);
                }
                if (remaining.Count != 0) throw Conflict(folder);
                return true;
            }
        }

        // The overloads let tests exercise a private directory without pointing
        // Windows profile settings or the wizard at a different location.
        internal static bool IsReady(string root)
        {
            try { return Prepare(root, null) != null; }
            catch (IOException) { return false; }
            catch (UnauthorizedAccessException) { return false; }
        }

        internal static string Install(string root, Stream stream)
        {
            if (stream == null || !stream.CanSeek || stream.Length != PackageBytes)
                throw new InvalidDataException(Damaged);
            stream.Position = 0;
            if (Hash(stream) != Release) throw new InvalidDataException(Damaged);
            stream.Position = 0;
            using (var zip = new ZipArchive(stream, ZipArchiveMode.Read, true)) {
                if (zip.Entries.Count != Files.Count) throw new InvalidDataException(Damaged);
                foreach (string name in Files.Keys) {
                    var entry = zip.GetEntry(name);
                    if (entry == null || entry.ExternalAttributes != 0) throw new InvalidDataException(Damaged);
                }
                return Prepare(root, zip);
            }
        }

        // A null archive is a read-only probe. No directories are created until
        // the user asks for installation and the whole ZIP has passed verification.
        static string Prepare(string root, ZipArchive zip)
        {
            string target = Destination(root), parent = Path.GetDirectoryName(target);
            using (var app = Open(Path.GetDirectoryName(parent), true, zip != null)) {
                if (app == null) return null;
                using (var drafts = Open(parent, true, zip != null)) {
                    if (drafts == null) return null;
                    if (Verified(target)) return target;
                    return zip == null ? null : Publish(parent, target, zip);
                }
            }
        }

        static string Publish(string parent, string target, ZipArchive zip)
        {
            string stage = Path.Combine(parent, ".setup-" + Path.GetRandomFileName());
            var written = new List<string>();
            if (!CreateDirectory(stage, IntPtr.Zero)) throw AccessError(stage, Marshal.GetLastWin32Error());
            try {
                using (var temp = Open(stage, true)) {
                    if (temp == null) throw AccessError(stage, 3);
                    foreach (string name in Files.Keys) {
                        using (var source = zip.GetEntry(name).Open())
                        using (var file = new FileStream(Path.Combine(stage, name), FileMode.CreateNew, FileAccess.Write)) {
                            source.CopyTo(file);
                            written.Add(name);
                        }
                    }
                    if (!Verified(stage)) throw new InvalidDataException(Damaged);
                }
                try { Directory.Move(stage, target); }
                catch (IOException) {
                    if (!Verified(target)) throw;
                    return target; // Another setup published the same verified release.
                }
                stage = null;
                if (!Verified(target)) throw Conflict(target);
                return target;
            } finally {
                if (stage != null) DiscardStage(stage, written);
            }
        }

        // Never recursively delete a directory or clean up another run's files.
        static void DiscardStage(string stage, List<string> written)
        {
            try {
                using (var temp = Open(stage, true)) {
                    if (temp == null) return;
                    foreach (string name in written) {
                        string path = Path.Combine(stage, name);
                        if (Matches(path, Files[name])) File.Delete(path);
                    }
                }
                Directory.Delete(stage, false);
            } catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }
}
