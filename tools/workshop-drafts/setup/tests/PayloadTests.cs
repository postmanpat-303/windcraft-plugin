// Compile with Payload.cs and Workshop.zip as a resource in a private test
// directory. Every test writes only to a new folder beside this test executable.
using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading.Tasks;

namespace WindCraft
{
    internal static class PayloadTests
    {
        static readonly string Scratch = Path.Combine(AppDomain.CurrentDomain.BaseDirectory,
            "payload-" + Path.GetRandomFileName());
        static readonly string[] Names = { "LICENSE", "manifest.json", "open.js", "windcraft.js" };
        static byte[] package;

        static void Check(bool success, string message)
        {
            if (!success) throw new Exception(message);
        }

        static string Profile(string name)
        {
            string path = Path.Combine(Scratch, name);
            Check(!Directory.Exists(path), "Expected a new fixture");
            return Directory.CreateDirectory(path).FullName;
        }

        static string Target(string root)
        {
            return Path.Combine(root, "WindCraft", "Workshop drafts", "1.1.0");
        }

        static string Install(string root)
        {
            using (var stream = new MemoryStream(package, false)) return Payload.Install(root, stream);
        }

        static string Snapshot(string path)
        {
            FileAttributes attributes = File.GetAttributes(path);
            string header = path + "|" + attributes + "|" + File.GetLastWriteTimeUtc(path).Ticks;
            if ((attributes & FileAttributes.ReparsePoint) != 0) return header;
            if ((attributes & FileAttributes.Directory) == 0) return header + Convert.ToBase64String(File.ReadAllBytes(path));
            return header + String.Concat(Directory.GetFileSystemEntries(path).OrderBy(p => p).Select(Snapshot));
        }

        static void Reject(string root)
        {
            string before = Snapshot(root);
            Check(!Payload.IsReady(root), "Unsafe folder was accepted in " + root);
            try { Install(root); }
            catch (IOException e) {
                Check(e.Message.Contains("move it") && e.Message.Contains(root), "Expected a useful conflict message");
                Check(before == Snapshot(root), "Setup changed an existing item in " + root);
                return;
            }
            throw new Exception("Expected a conflict in " + root);
        }

        static void BadPackage(string root)
        {
            string before = Snapshot(root);
            byte[] changed = (byte[])package.Clone();
            changed[changed.Length / 2] ^= 1;
            foreach (var stream in new MemoryStream[] { null, new MemoryStream(), new MemoryStream(changed) }) {
                using (stream) {
                    try { Payload.Install(root, stream); }
                    catch (InvalidDataException e) {
                        Check(e.Message.Contains("Download"), "Expected recovery advice for damaged ZIP");
                        Check(before == Snapshot(root), "Invalid package changed the profile");
                        continue;
                    }
                    throw new Exception("Accepted a missing, truncated or changed package");
                }
            }
        }

        static string InstallAndRepeat()
        {
            string root = Profile("Zo\u00eb's & \u98a8 [drafts] 100%");
            Check(!Payload.IsReady(root) && Directory.GetFileSystemEntries(root).Length == 0, "Probe wrote files");
            BadPackage(root);
            string folder = Target(root), parent = Path.GetDirectoryName(folder);
            string older = Directory.CreateDirectory(Path.Combine(parent, "1.0.0")).FullName;
            File.WriteAllText(Path.Combine(older, "keep.txt"), "Old version and user files");
            string original = Snapshot(older);
            Check(Install(root) == folder && Payload.IsReady(root), "Install did not return the correct ready folder");
            Check(Directory.GetFileSystemEntries(folder).Select(Path.GetFileName)
                .OrderBy(n => n, StringComparer.Ordinal).SequenceEqual(Names), "Unexpected installed file set");
            using (var zip = new ZipArchive(new MemoryStream(package, false))) {
                foreach (string name in Names) {
                    string path = Path.Combine(folder, name);
                    using (var source = zip.GetEntry(name).Open())
                    using (var bytes = new MemoryStream()) {
                        source.CopyTo(bytes);
                        Check(bytes.ToArray().SequenceEqual(File.ReadAllBytes(path)), "Different bytes in " + name);
                    }
                    File.SetLastWriteTimeUtc(path, new DateTime(2001, 1, 1, 0, 0, 0, DateTimeKind.Utc));
                }
            }
            Check(Snapshot(older) == original && Directory.GetFileSystemEntries(parent).Length == 2,
                "Changed a sibling or left a staging directory");
            string before = Snapshot(root);
            Check(Install(root) == folder && Payload.IsReady(root) && Snapshot(root) == before,
                "A repeat installation changed files");
            BadPackage(root);
            return folder;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern bool CreateHardLink(string link, string existing, IntPtr security);

        static void Conflicts(string clean)
        {
            foreach (string part in new[] { "WindCraft", @"WindCraft\Workshop drafts", @"WindCraft\Workshop drafts\1.1.0" }) {
                string root = Profile("block-" + Path.GetFileName(part));
                string file = Path.Combine(root, part);
                Directory.CreateDirectory(Path.GetDirectoryName(file));
                File.WriteAllText(file, "User file");
                Reject(root);
            }
            foreach (string problem in new[] { "empty", "missing", "extra", "modified", "directory", "case", "hardlink" }) {
                string root = Profile(problem), folder = Directory.CreateDirectory(Target(root)).FullName;
                if (problem != "empty") foreach (string name in Names) {
                    string path = Path.Combine(folder, name), original = Path.Combine(clean, name);
                    if (name != "open.js") File.Copy(original, path);
                    else switch (problem) {
                        case "missing": break;
                        case "modified":
                            byte[] changed = File.ReadAllBytes(original);
                            changed[0] ^= 1;
                            File.WriteAllBytes(path, changed);
                            break;
                        case "directory": Directory.CreateDirectory(path); break;
                        case "case": File.Copy(original, Path.Combine(folder, "Open.js")); break;
                        case "hardlink":
                            string unrelated = Path.Combine(root, "unrelated");
                            File.Copy(original, unrelated);
                            if (!CreateHardLink(path, unrelated, IntPtr.Zero))
                                throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
                            break;
                        default: File.Copy(original, path); break;
                    }
                }
                if (problem == "extra") File.WriteAllText(Path.Combine(folder, "my notes.txt"), "Keep these");
                Reject(root);
            }
        }

        // Simulate another program creating the destination during extraction.
        sealed class CompetingWrite : MemoryStream
        {
            readonly string folder;
            internal CompetingWrite(string target) : base(package, false) { folder = target; }
            public override int Read(byte[] buffer, int offset, int count)
            {
                string parent = Path.GetDirectoryName(folder);
                if (!Directory.Exists(folder) && Directory.Exists(parent) &&
                    Directory.GetDirectories(parent, ".setup-*").Length != 0) {
                    Directory.CreateDirectory(folder);
                    File.WriteAllText(Path.Combine(folder, "note.txt"), "Keep");
                }
                return base.Read(buffer, offset, count);
            }
        }

        static void Concurrency()
        {
            string root = Profile("concurrent"), target = Target(root);
            Parallel.For(0, 6, i => Check(Install(root) == target, "Wrong concurrent installation folder"));
            Check(Payload.IsReady(root) && Directory.GetFileSystemEntries(Path.GetDirectoryName(target)).Length == 1,
                "Concurrent installs left partial files");
            root = Profile("occupied");
            target = Target(root);
            using (var stream = new CompetingWrite(target)) {
                try { Payload.Install(root, stream); }
                catch (IOException) {
                    Check(Directory.GetFileSystemEntries(Path.GetDirectoryName(target)).Length == 1 &&
                        Directory.GetFileSystemEntries(target).Length == 1 &&
                        File.ReadAllText(Path.Combine(target, "note.txt")) == "Keep", "Overwrote a competing file");
                    return;
                }
                throw new Exception("Expected a conflict during publication");
            }
        }

        public static int Main()
        {
            try {
                Check(!Directory.Exists(Scratch), "The temporary folder must be new");
                Directory.CreateDirectory(Scratch);
                using (var stream = typeof(PayloadTests).Assembly.GetManifestResourceStream("Workshop.zip"))
                using (var copy = new MemoryStream()) {
                    stream.CopyTo(copy);
                    package = copy.ToArray();
                }
                Conflicts(InstallAndRepeat());
                Concurrency();
                Console.WriteLine("Passed ZIP integrity, exact files, repeat use, conflicts and concurrent setup in " + Scratch);
                return 0;
            } catch (Exception e) { Console.Error.WriteLine(e); return 1; }
        }
    }
}
