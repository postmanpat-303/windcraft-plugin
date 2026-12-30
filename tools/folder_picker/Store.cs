// The only settings writer is SolidCraft. The app and CLI share the approved
// package through --keep-plugin-approvals. Never read or edit their JSON stores.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Web.Script.Serialization;
using Json = System.Collections.Generic.Dictionary<string,object>;

internal static class Local
{
    internal static readonly StringComparer Names = StringComparer.OrdinalIgnoreCase;

    internal static void Require(bool ok, string error)
    {
        if (!ok) throw new InvalidOperationException(error);
    }

    // Do not turn a relative, UNC, device, hidden segment or an alternate data
    // stream into permission for some other path. Keep Unicode spelling intact.
    internal static string PathName(string path)
    {
        const string message = "Choose a local folder using its full drive and folder name.";
        Require(!String.IsNullOrEmpty(path) && Regex.IsMatch(path, @"^[A-Za-z]:[\\/]") &&
                !path.Any(Char.IsControl), message);
        string drive = path.Substring(0, 3).Replace('/', '\\');
        var type = new DriveInfo(drive).DriveType;
        Require(type == DriveType.Fixed || type == DriveType.Removable || type == DriveType.Ram ||
                type == DriveType.NoRootDirectory, message); // An old drive may have been unplugged.
        string part = path.Substring(3).Replace('/', '\\').TrimEnd('\\');
        if (part != "") foreach (var piece in part.Split('\\')) {
            Require(piece.Length > 0 && !piece.EndsWith(".") && !piece.EndsWith(" ") &&
                    piece.IndexOfAny(Path.GetInvalidFileNameChars()) == -1, message);
        }
        return Path.GetFullPath(drive + part);
    }

    internal static string Folder(string path)
    {
        var name = PathName(path);
        Require(Directory.Exists(name), "Choose a folder that already exists on this computer.\n\n" + name);
        // The folder picker can return a junction. Never follow one to a
        // different drive or share using a permission for the displayed name.
        for (var p = new DirectoryInfo(name); p != null; p = p.Parent)
            Require((p.Attributes & FileAttributes.ReparsePoint) == 0,
                    "Choose the actual folder instead of a linked folder.\n\n" + p.FullName);
        return name;
    }

    internal static string PlateFolder(string path)
    {
        const string message = "Choose a dedicated local folder. Leave out hidden folders, device names and special control characters.";
        var name=PathName(path);
        Require(name.Length>3 && Encoding.UTF8.GetByteCount(name)<=760 &&
                !Regex.IsMatch(name, @"[\u2028-\u202f\u2066-\u2069\u200e\u200f]"),message);
        foreach (var piece in name.Substring(3).Split('\\')) {
            string stem=piece.Split('.')[0].TrimEnd().ToUpperInvariant();
            Require(!piece.StartsWith(".") && !Regex.IsMatch(stem,
                @"^(CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|CLOCK\$|(?:COM|LPT)[0-9¹²³])$"),message);
        }
        return Folder(name);
    }

    internal static bool Within(string root, string dest)
    {
        return Names.Equals(root, dest) ||
               dest.StartsWith(root.TrimEnd('\\') + @"\", StringComparison.OrdinalIgnoreCase);
    }

    internal static string Digest(Stream data)
    {
        using (var alg = SHA256.Create())
            return BitConverter.ToString(alg.ComputeHash(data)).Replace("-", "").ToLowerInvariant();
    }

    internal static bool Matches(string path, string digest)
    {
        try {
            var file = new FileInfo(PathName(path));
            if (!file.Exists || (file.Attributes & FileAttributes.ReparsePoint) != 0) return false;
            using (var input = file.OpenRead()) return Digest(input) == digest;
        } catch (Exception) { return false; }
    }

    internal static string Serialize(object o)
    {
        return new JavaScriptSerializer {MaxJsonLength=16*1024*1024}.Serialize(o);
    }
}

internal interface IHost
{
    string PluginPath { get; }
    Json Run(string command, object arguments);
}

internal sealed class Host : IHost, IDisposable
{
    readonly string cli;
    readonly string sandbox;
    readonly FileStream binary;
    public string PluginPath {get; private set;}

    internal Host(string program, string profile = null)
    {
        cli = Local.PathName(program);
        Local.Require(Local.Names.Equals(Path.GetFileName(cli), "solidcraft-cli.exe"), Desktop.NoCli);
        if (profile != null) {
            sandbox = Local.Folder(profile);
            foreach (var dir in new[]{"plugins","settings","local","roaming","temp"})
                Local.Folder(Path.Combine(sandbox, dir));
        }
        string plugins = sandbox == null ?
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "SolidCraft", "plugins")
            : Path.Combine(sandbox, "plugins");
        PluginPath = Path.Combine(plugins, "windcraft");
        // Keep a read-only lock while issuing commands to the reviewed binary.
        binary = File.OpenRead(cli);
        if (Local.Digest(binary) != Build.Cli) { binary.Dispose(); throw new InvalidOperationException(Desktop.NoCli); }
    }

    public void Dispose() { binary.Dispose(); }

    public Json Run(string command, object arguments)
    {
        // Commands, paths and options go through JSON on stdin. The folder
        // name is never evaluated by a command shell or passed as an argument.
        var request = new[]{new {command=command, @params=arguments}};
        var input = Encoding.UTF8.GetBytes(Local.Serialize(request));
        string options = "--keep-plugin-approvals run - --results";
        if (sandbox != null) options = "--plugins-dir \"" + Path.Combine(sandbox, "plugins") + "\" " + options;
        var start = new ProcessStartInfo(cli, options) {
            UseShellExecute=false, CreateNoWindow=true, RedirectStandardInput=true,
            RedirectStandardOutput=true, RedirectStandardError=true,
            StandardOutputEncoding=Encoding.UTF8, StandardErrorEncoding=Encoding.UTF8,
            WorkingDirectory=sandbox ?? Path.GetDirectoryName(cli)
        };
        if (sandbox != null) {
            start.EnvironmentVariables["LOCALAPPDATA"]=Path.Combine(sandbox,"local");
            start.EnvironmentVariables["APPDATA"]=Path.Combine(sandbox,"roaming");
            start.EnvironmentVariables["SOLIDCRAFT_SETTINGS_DIR"]=Path.Combine(sandbox,"settings");
            start.EnvironmentVariables["TEMP"]=start.EnvironmentVariables["TMP"]=Path.Combine(sandbox,"temp");
        }
        using (var proc = Process.Start(start)) {
            var text = proc.StandardOutput.ReadToEndAsync();
            var errors = proc.StandardError.ReadToEndAsync();
            using (var stdin = proc.StandardInput.BaseStream) stdin.Write(input,0,input.Length);
            if (!proc.WaitForExit(60000)) {
                if (!proc.HasExited) proc.Kill();
                throw new TimeoutException("SolidCraft took too long to respond. Reopen this tool to check the current folder.");
            }
            Task.WaitAll(text, errors);
            if (proc.ExitCode != 0) {
                var detail = errors.Result.Trim();
                if (detail.Length > 450) detail = detail.Substring(0,450);
                throw new InvalidOperationException("SolidCraft could not complete " + command + ".\n\n" + detail);
            }
            var json = new JavaScriptSerializer {MaxJsonLength=16*1024*1024};
            var reply = json.Deserialize<Json[]>(text.Result);
            Local.Require(reply != null && reply.Length == 1 && reply[0] != null,
                          "Unexpected response from SolidCraft. Reopen the folder manager.");
            return reply[0];
        }
    }
}

internal sealed class Snapshot
{
    internal readonly string Root, SavedRoot, Saved, RelativeSave;
    internal Snapshot(string root, string stored, string dest, string child=null) {
        Root=root; SavedRoot=stored; Saved=dest;
        // Never treat a stale display path as permission. A first-run save
        // has only a relative suffix, resolved under the verified host grant.
        if (stored=="" && dest=="" && child!=null) {
            Local.Require(!Path.IsPathRooted(child) && !child.Contains(":") &&
                (child=="" || child.Split('/').All(p=>p.Length>0 && !p.StartsWith(".") && !p.Contains("\\"))),
                "Check the subfolder in WindCraft.");
            var path=Local.PathName(Path.Combine(root,child));
            Local.Require(Local.Within(root,path),"Choose a subfolder in the approved folder.");
            // Compare only the saved suffix during an approved grant switch.
            // Root changes between review and confirmation, the setting does not.
            RelativeSave=child;
        }
    }
    internal bool Synced {
        get {
            try {
                return Root==Local.PathName(SavedRoot) &&
                       Local.Within(Root, Local.PathName(Saved));
            } catch (Exception) { return false; }
        }
    }
    internal bool CanOpen { get {return Synced || RelativeSave!=null;} }
    internal string Active {
        get {
            if (Synced) return Local.PathName(Saved);
            return RelativeSave==null ? Root : Local.PathName(Path.Combine(Root,RelativeSave));
        }
    }
    internal bool SameData(Snapshot other) {
        return SavedRoot==other.SavedRoot && Saved==other.Saved && RelativeSave==other.RelativeSave;
    }
    internal bool IsSet(string folder) {
        return Synced && Local.Names.Equals(Root, folder) && Local.Names.Equals(Active, folder);
    }
}

internal sealed class Store
{
    const long Fuel = 10000000000;
    const int Memory = 64;
    const string Mismatch="Use the folder tool supplied with your installed WindCraft version. Check that WindCraft " +
        Build.Version + " is enabled and approved for a write-only plates folder in SolidCraft.";
    const string Changed="The folder changed while this window was open. Reopen the folder tool to check the new location.";
    internal const string Missing="Keep the original " + Build.ZipName + " beside this tool to change the approved folder.";
    readonly IHost host;
    readonly string zip;

    internal Store(IHost client, string archive) {host=client; zip=archive;}
    internal bool Available {get {return Local.Matches(zip, Build.Archive);}}
    static object Value(Json obj, string key) {
        object item;
        return obj!=null && obj.TryGetValue(key, out item) ? item : null;
    }
    static string Text(Json obj, string key) {return Value(obj,key) as string;}
    static Json Map(Json obj, string key) {return Value(obj,key) as Json;}
    static object[] ArrayOf(Json obj, string key) {
        var list=Value(obj,key) as System.Collections.IList;
        return list==null ? null : list.Cast<object>().ToArray();
    }
    static bool Empty(Json obj, string key) {
        return Value(obj,key)==null || (ArrayOf(obj,key)!=null && ArrayOf(obj,key).Length==0);
    }
    static bool No(Json obj, string key) {return Value(obj,key)==null || false.Equals(Value(obj,key));}
    static void Check(bool success) {Local.Require(success,Mismatch);}

    static Json OnlyPlates(Json meta, string key)
    {
        var items=ArrayOf(meta,key);
        Check(items != null && items.Length==1 && Empty(meta,"command_groups") && No(meta,"input_folder")
              && No(meta,"net") && No(meta,"clock"));
        var item=items[0] as Json;
        Check(Text(item,"name")=="plates" && true.Equals(Value(item,"write")) && No(item,"read"));
        return item;
    }

    static void Limits(Json limits) {
        Check(Convert.ToInt64(Value(limits,"fuel"))==Fuel && Convert.ToInt32(Value(limits,"memory_mib"))==Memory);
    }

    string Review()
    {
        var inventory=ArrayOf(host.Run("plugin.list",new {}),"plugins");
        Check(inventory!=null);
        var plugins=inventory.OfType<Json>().Where(x=>Text(Map(x,"manifest"),"id")=="windcraft").ToArray();
        Check(plugins.Length==1 && false.Equals(Value(plugins[0],"disabled")));
        var manifest=Map(plugins[0],"manifest");
        Check(Text(manifest,"version")==Build.Version);
        var runtime=Map(manifest,"runtime");
        var entries=ArrayOf(runtime,"entries");
        Check(entries!=null && entries.OfType<Json>().Any(x=>Text(x,"name")=="folder"));
        OnlyPlates(Map(runtime,"permissions"),"files");
        Limits(Map(runtime,"limits"));
        var grants=ArrayOf(host.Run("plugin.grants",new {}),"grants");
        Check(grants!=null);
        var active=grants.OfType<Json>().Where(x=>Text(x,"id")=="windcraft").ToArray();
        Check(active.Length==1 && Text(active[0],"status")=="current" && Text(active[0],"package_hash")==Build.Approval);
        Limits(active[0]);
        return Local.PathName(Text(OnlyPlates(active[0],"folders"),"folder"));
    }

    void Publish(string folder, bool dry)
    {
        Local.Require(Available, Missing);
        var policy=new {fuel=Fuel,memory_mib=Memory,
                         folders=new[]{new {name="plates",path=folder,read=false,write=true}}};
        var report=host.Run("plugin.install",new {path=zip,approval=Build.Approval,archive=Build.Archive,
                           replace=true,approve=policy,dry_run=dry});
        Check(Text(report,"id")=="windcraft" && Text(report,"version")==Build.Version &&
              Text(report,"archive")==Build.Archive && Text(report,"approval")==Build.Approval &&
              Local.Names.Equals(Local.PathName(Text(report,"folder")),Local.PathName(host.PluginPath)) &&
              (!dry).Equals(Value(report,"installed")));
        Limits(Map(report,"limits"));
        OnlyPlates(Map(report,"permissions"),"files");
    }

    Snapshot State(string root, bool sync)
    {
        var reply=host.Run("plugin.run",new {path=host.PluginPath,approval=Build.Approval,
              entry="folder",@params=sync ? (object)new {root=root} : new {}});
        var result=Map(reply,"result");
        Check(Text(result,"root")!=null && Text(result,"destination")!=null);
        return new Snapshot(root,Text(result,"root"),Text(result,"destination"),Text(result,"subfolder"));
    }

    internal Snapshot Read() {return State(Review(),false);}

    // Called only after the person confirms the displayed root and selection.
    // Re-consent must never broaden any permission or install another package.
    internal Snapshot Change(Snapshot before, string choice)
    {
        string selected=Local.PlateFolder(choice);
        var current=Read();
        Local.Require(Local.Names.Equals(current.Root,before.Root) && current.SameData(before),Changed);
        if (current.IsSet(selected)) return current;
        bool replacing=!Local.Names.Equals(current.Root,selected);
        if (!replacing) selected=current.Root; // Match the exact grant spelling in the host dialog.
        if (replacing) Publish(selected,true);
        Local.Require(Local.Names.Equals(Review(),current.Root),Changed);
        try {
            if (replacing) Publish(selected,false);
            Local.Require(Local.Names.Equals(Review(),selected),Changed);
            var prior=State(selected,false);
            Local.Require(prior.SameData(before),Changed);
            Local.Require(State(selected,true).IsSet(selected),"WindCraft could not remember your selection.");
            var confirmed=Read();
            Local.Require(confirmed.IsSet(selected),Changed);
            return confirmed;
        } catch (Exception failure) {
            string note="Reopen the tool to check the approved folder before saving.";
            try {
                var now=Read();
                if (now.IsSet(selected)) return now;
                if (Local.Names.Equals(now.Root,before.Root)) note="The original folder is still approved.";
                else if (replacing && Local.Names.Equals(now.Root,selected) && now.SameData(before)
                         && Directory.Exists(before.Root)) {
                    // Undo only the change we just made. Leave concurrent changes alone.
                    Publish(before.Root,true);
                    var last=Read();
                    if (Local.Names.Equals(last.Root,selected) && last.SameData(before)) {
                        Publish(before.Root,false);
                        var restored=Read();
                        if (Local.Names.Equals(restored.Root,before.Root) && restored.SameData(before))
                            note="The original folder has been restored.";
                    }
                }
            } catch (Exception) { /* report the pending check below */ }
            throw new InvalidOperationException(note+"\n\n"+failure.Message, failure);
        }
    }
}
