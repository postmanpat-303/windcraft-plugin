// Compiled only by tests/folder_picker.py. Never part of either Windows app.
// Calls go to an isolated local CLI, with deterministic faults injected here.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using System.Web.Script.Serialization;
using Json = System.Collections.Generic.Dictionary<string,object>;

internal class Tests : IHost
{
    readonly Host host;
    string fault;
    int writes, installs, reviews;
    internal Tests(Host client) {host=client;}
    public string PluginPath { get {return host.PluginPath;} }
    public Json Run(string command, object arguments)
    {
        if (command=="plugin.run" || command=="plugin.install") {
            var args=new JavaScriptSerializer().Deserialize<Json>(Local.Serialize(arguments));
            if (command=="plugin.install") {
                if ((bool)args["dry_run"]) reviews++;
                else {installs++;Assert(installs==reviews,"installation without review");}
                Assert((bool)args["replace"] && (string)args["approval"]==Build.Approval &&
                       (string)args["archive"]==Build.Archive,"missing hash pin");
            } else if (((Json)args["params"]).ContainsKey("root")) {
                writes++;
                if (fault=="sync") throw new Exception("injected sync failure");
            }
        }
        var result=host.Run(command,arguments);
        if (command=="plugin.grants") {
            Json grant=(Json)((IList)result["grants"])[0];
            Json folder=(Json)((IList)grant["folders"])[0];
            switch(fault) {
                case "hash": grant["package_hash"]="changed";break;
                case "groups": grant["command_groups"]=new[]{"file"}; break;
                case "version": grant["status"]="changed"; break;
                case "read": folder["read"]=true;break;
                case "write": folder["write"]=false;break;
                case "denied": grant["folders"]=new object[]{};break;
                case "budget":grant["fuel"]=999;break;
            }
        }
        if(command=="plugin.install" && fault=="archive")result["archive"]="damaged";
        return result;
    }

    static void Assert(bool value,string label) {if(!value)throw new Exception("Failed: "+label);}
    static void Refuses(Action f,string text)
    {
        try {f();} catch(Exception e) {if (e.Message.Contains(text))return;throw;}
        throw new Exception("Expected refusal: "+text);
    }

    void Check(string profile,string action)
    {
        var store=new Store(this,Desktop.ZipPath);
        var first=store.Read();
        string next=Path.Combine(profile,"Zoë's & Wind 風");
        switch(action) {
            case "reject":
                foreach (var tag in new[]{"hash","groups","version","read","write","denied","budget"}) {
                    fault=tag;
                    Refuses(()=>store.Read(),"supplied with");
                }
                fault="archive";
                Refuses(()=>store.Change(first,next),"supplied with");
                fault="";
                foreach (var path in new[]{@"C:\",@"C:\temp\.hidden", @"\\server\share", @"..\outside", @"C:\A\..\B",
                    @"C:\temp\CON.txt",@"C:\temp\LPT2",@"C:\temp\head.",@"C:\temp\head ",@"C:\temp\bad:name",
                    @"C:\tmp\NUL", @"C:\tmp\COM¹", "C:\\temp\\\u202eabc", "C:\\temp\\open\nhere"})
                    Refuses(()=>Local.PlateFolder(path),"Choose");
                Refuses(()=>store.Change(new Snapshot(next,"",""),first.Root),"changed while");
                Assert(!Local.Within(first.Root,first.Root+" more"),"sibling prefix");
                foreach (string invalid in new[]{"/outside","../outside","a/b/..","a/.hidden",
                        @"C:\Outside",@"\\share\folder",@"a\..\b","a:stream","a//b"})
                    Refuses(()=>new Snapshot(first.Root,"","",invalid),"subfolder");
                Assert(!new Snapshot(first.Root,next,next,"Web").CanOpen,"stale mapping cannot use relative shortcuts");
                var previous=new Snapshot(first.Root,"","","Web/Blue");
                Assert(previous.SameData(new Snapshot(next,"","","Web/Blue")),"same preference on a grant switch");
                Assert(!previous.SameData(new Snapshot(next,"","","Web/Red")),"concurrent subfolder change");
                Assert(writes==0 && installs==0,"refusals are read-only");
                break;
            case "sync":
                Assert(!first.Synced,"unsynced installation");
                Assert(store.Change(first,first.Root).IsSet(first.Root),"sync");
                Assert(installs==0 && writes==1,"same root never reinstalled");
                break;
            case "same":
                Assert(store.Change(first,first.Root.ToLowerInvariant()+@"\").IsSet(first.Root),"same folder alias");
                Assert(installs==0 && writes==0,"same folder is a no-op");
                break;
            case "missing":
                Refuses(()=>store.Change(first,next),"Keep the original");
                Assert(installs==0 && writes==0,"missing ZIP");
                break;
            case "move":
                Assert(store.Change(first,next).IsSet(next),"change confirmed");
                Assert(installs==1 && writes==1,"change once");
                break;
            case "rollback":
                fault="sync";
                Refuses(()=>store.Change(first,next),"original folder has been restored");
                var check=store.Read();
                Assert(check.Root==first.Root && check.SameData(first),"rollback");
                Assert(installs==2 && writes==1,"exactly one rollback");
                break;
            case "draw":
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                using (var form=new Picker(store)) {
                    form.Present(first,false);
                    // Render just the client panel. It is never attached to a
                    // visible window or allowed to trigger Shown.
                    using(var panel=form.Controls[0]){
                        form.Controls.Remove(panel);
                        panel.Dock=DockStyle.None;
                        panel.Font=form.Font;
                        panel.BackColor=form.BackColor;
                        panel.Size=form.ClientSize;
                        panel.CreateControl();
                        panel.PerformLayout();
                        using(var image=new Bitmap(panel.Width,panel.Height)){
                            panel.DrawToBitmap(image,new Rectangle(Point.Empty,panel.Size));
                            image.Save(Path.Combine(profile,"form.png"));
                        }
                    }
                    Assert(!form.Visible,"no desktop window");
                }
                Assert(installs==0 && writes==0,"dismissed picker");
                break;
            default: throw new InvalidOperationException("Unknown test.");
        }
    }

    [STAThread]
    public static int Main(string[] args)
    {
        try {
            string profile=Local.Folder(args[0]);
            Assert(File.Exists(Path.Combine(profile,"windcraft-temporary-profile")) &&
                   Path.GetDirectoryName(profile)==AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\'),"isolated test only");
            using(var h=new Host(args[1],profile)) new Tests(h).Check(profile,args[2]);
            Console.WriteLine("Passed "+args[2]);
            return 0;
        } catch(Exception e) {Console.WriteLine(e);return 1;}
    }
}
