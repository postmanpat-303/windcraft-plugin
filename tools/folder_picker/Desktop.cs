using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows.Forms;

internal static class Desktop
{
    internal const string NoCli="This tool needs the matching SolidCraft 0.78 CLI. Choose the original solidcraft-cli.exe beside SolidCraft. If you have updated SolidCraft, use the matching WindCraft tools or change the folder in Preferences → Plugins.";
    const string Name="solidcraft-cli.exe";
    internal static readonly string ZipPath=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,Build.ZipName);

    static IEnumerable<string> Candidates()
    {
        yield return Path.Combine(AppDomain.CurrentDomain.BaseDirectory,Name);
        foreach (var proc in Process.GetProcessesByName("solidcraft")) {
            string path=null;
            using (proc) try {path=Path.GetDirectoryName(proc.MainModule.FileName);} catch (Exception) {}
            if (path!=null) yield return Path.Combine(path,Name);
        }
        foreach (string folder in new[]{
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),"SolidCraft"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","SolidCraft"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments),"GrokPrograms","SolidCraft")
        }) {
            yield return Path.Combine(folder,Name);
            string[] ports;
            try {ports=Directory.GetDirectories(Local.Folder(folder),"solidcraft-*-windows-x64-portable");}
            catch (Exception) {continue;}
            foreach (var path in ports) yield return Path.Combine(path,Name);
        }
    }

    static string ChooseCli()
    {
        string found=Candidates().Distinct(Local.Names).FirstOrDefault(f=>Local.Matches(f,Build.Cli));
        if (found!=null) return found;
        using (var dialog=new OpenFileDialog {
            Title="Select the SolidCraft 0.78 command line app", Filter="SolidCraft CLI|solidcraft-cli.exe",
            FileName=Name, CheckFileExists=true, RestoreDirectory=true
        }) return dialog.ShowDialog()==DialogResult.OK ? dialog.FileName : null;
    }

    // Only quick saves with a matching WindCraft filename, 3MF structure and
    // checksum qualify. A file saved under a different user name is left alone.
    static readonly Regex Numbered=new Regex(
        @"^WindCraft - ([0-9]{4,20}) - .+ - ([0-9A-Fa-f]{8})\.3mf$", RegexOptions.CultureInvariant);

    internal static string Latest(Snapshot info)
    {
        Local.Require(info.CanOpen,"Save a project with Export plates first, or confirm your folder in Change WindCraft folder.");
        var root=Local.Folder(info.Active);
        var candidates=new DirectoryInfo(root).EnumerateFiles("WindCraft - *.3mf",SearchOption.TopDirectoryOnly)
            .Where(f=>(f.Attributes & (FileAttributes.ReparsePoint|FileAttributes.Hidden|FileAttributes.System))==0
                  && f.Length>0 && f.Length<=1048576 && Numbered.IsMatch(f.Name))
            .OrderByDescending(f=>f.LastWriteTimeUtc)
            .ThenByDescending(f=>Numbered.Match(f.Name).Groups[1].Value.PadLeft(20,'0'),StringComparer.Ordinal);
        foreach (var file in candidates) {
            try {
                using (var input=file.OpenRead()) {
                    uint crc=0xffffffff;
                    byte[] buf=new byte[16384];
                    int n;
                    while ((n=input.Read(buf,0,buf.Length))>0)
                        for (var i=0;i<n;i++) {
                            crc^=buf[i];
                            for (var b=0;b<8;b++) crc=(crc>>1)^((crc&1)!=0 ? 0xedb88320u : 0u);
                        }
                    if (!Local.Names.Equals((~crc).ToString("X8"),Numbered.Match(file.Name).Groups[2].Value)) continue;
                    input.Position=0;
                    using (var zip=new ZipArchive(input,ZipArchiveMode.Read)) {
                        var model=zip.GetEntry("3D/3dmodel.model");
                        if (model==null || zip.GetEntry("Metadata/model_settings.config")==null ||
                           zip.GetEntry("Metadata/project_settings.config")==null) continue;
                        using (var r=new StreamReader(model.Open(),Encoding.UTF8)) {
                            char[] header=new char[3072];
                            int length=r.ReadBlock(header,0,header.Length);
                            if (new String(header,0,length).Contains("WindCraft recipe WC2/")) return file.FullName;
                        }
                    }
                }
            } catch (InvalidDataException) {continue;}
        }
        return null;
    }

    static void CheckResult(object value)
    {
        var data=Encoding.UTF8.GetBytes(Local.Serialize(value)+Environment.NewLine);
        using (var stream=Console.OpenStandardOutput()) stream.Write(data,0,data.Length);
    }

    static int Check(string[] args)
    {
        // Release smoke test. Never open a UI, change a grant or run any
        // settings writer. The caller must pass a separate test profile.
        try {
            Local.Require(args.Length==3,"Usage: --check ISOLATED_PROFILE SOLIDCRAFT_CLI");
            using (var client=new Host(args[2],args[1])) {
                var store=new Store(client,ZipPath);
                var state=store.Read();
                string latest=state.CanOpen ? Latest(state) : null;
                CheckResult(new {root=state.Root,destination=state.Active,
                    synced=state.Synced,latest=latest,archive=store.Available});
                return 0;
            }
        } catch (Exception e) {CheckResult(new {error=e.Message});return 1;}
    }

    internal static void OpenExplorer(string path)
    {
        string explorer=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"explorer.exe");
        string folder=Local.Folder(path);
        if (folder.EndsWith(@"\")) folder+=".";
        Process.Start(new ProcessStartInfo(explorer,"\""+folder+"\""){UseShellExecute=false});
    }

    [STAThread]
    static int Main(string[] args)
    {
        if (args.Length!=0) return args[0]=="--check" ? Check(args) : 1;
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        try {
            var cli=ChooseCli();
            if (cli==null) return 0;
            using (var client=new Host(cli)) {
                var store=new Store(client,ZipPath);
#if LATEST
                var current=store.Read();
                var latest=Latest(current);
                Local.Require(latest!=null,"No numbered WindCraft project was found here.\n\n"+current.Active+
                    "\n\nChoose Model → Export plates → Snapmaker U1 → Save plates in SolidCraft first.");
                var app=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),
                                     "Snapmaker_Orca","snapmaker-orca.exe");
                Local.Require(File.Exists(app),"Open this file as a project in Snapmaker Orca.\n\n"+latest);
                Process.Start(new ProcessStartInfo(app,"\""+latest+"\"") {
                    WorkingDirectory=Path.GetDirectoryName(app),UseShellExecute=false
                });
#else
                using (var picker=new Picker(store)) Application.Run(picker);
#endif
            }
            return 0;
        } catch (Exception e) {
            MessageBox.Show(e.Message,"WindCraft",MessageBoxButtons.OK,MessageBoxIcon.Warning);
            return 1;
        }
    }
}

internal sealed class Picker : Form
{
    readonly Store store;
    readonly TextBox current=new TextBox(), target=new TextBox();
    readonly Button open=new Button(), browse=new Button(), use=new Button(), close=new Button();
    readonly Label message=new Label();
    readonly Color ink=Color.FromArgb(21,62,69), muted=Color.FromArgb(67,89,95), accent=Color.FromArgb(12,104,97);
    Snapshot info;
    bool working;
    float scale;
    int Px(int units) {return (int)Math.Ceiling(units*scale);}

    internal Picker(Store store)
    {
        this.store=store;
        Text="WindCraft  ·  Save folder";
        StartPosition=FormStartPosition.CenterScreen;
        AutoScaleMode=AutoScaleMode.None;
        Font=new Font("Segoe UI",10f);
        // All rows scale with the actual Windows text height, including the
        // two multiline fields. Very small desktops can scroll the form.
        scale=Math.Max(1f,TextRenderer.MeasureText("Ag",Font).Height/19f);
        Size work=Screen.PrimaryScreen.WorkingArea.Size;
        ClientSize=new Size(Math.Min(Px(654),work.Width-Px(32)),Math.Min(Px(496),work.Height-Px(72)));
        MinimumSize=new Size(Math.Min(Px(570),Width),Math.Min(Px(514),Height));
        AutoScroll=true;
        BackColor=Color.FromArgb(247,249,248); ForeColor=ink;
        MaximizeBox=true; ShowIcon=false;
        var grid=new TableLayoutPanel {Size=ClientSize,Padding=new Padding(Px(23),Px(18),Px(23),Px(16)),
            MinimumSize=new Size(Px(546),Px(486)),
            ColumnCount=2,RowCount=8};
        AutoScrollMinSize=grid.MinimumSize;
        SizeChanged+=(s,e)=>grid.Size=ClientSize;
        grid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent,100));
        grid.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute,Px(120)));
        foreach (int height in new[]{42,30,29,92,32,92,0,48})
            grid.RowStyles.Add(height==0 ? new RowStyle(SizeType.Percent,100) : new RowStyle(SizeType.Absolute,Px(height)));
        Controls.Add(grid);
        var header=Title("Where should WindCraft save?",16,ink);
        Span(grid,header,0);
        Span(grid,Title("For WindCraft plates and the optional workshop list",10,muted),1);
        Span(grid,Title("Current save folder",10,ink,true),2);
        Input(current,true); grid.Controls.Add(current,0,3);
        ButtonStyle(open,"Open"); grid.Controls.Add(open,1,3);
        Span(grid,Title("Approved folder   ·   Browse or paste a new location",10,ink,true),4);
        Input(target,false); grid.Controls.Add(target,0,5);
        ButtonStyle(browse,"Browse…"); grid.Controls.Add(browse,1,5);
        message.ForeColor=muted; message.UseMnemonic=false; message.Dock=DockStyle.Fill;
        message.TextAlign=ContentAlignment.MiddleLeft;
        Span(grid,message,6);
        var actions=new FlowLayoutPanel {Dock=DockStyle.Fill,FlowDirection=FlowDirection.RightToLeft,WrapContents=false};
        ButtonStyle(close,"Close"); ButtonStyle(use,"Use this folder");
        close.Width=Px(100);use.Width=Px(163);
        use.FlatStyle=FlatStyle.Flat;use.FlatAppearance.BorderSize=0;
        actions.Controls.Add(close);actions.Controls.Add(use);Span(grid,actions,7);
        AcceptButton=use;CancelButton=close;
        close.Click+=(s,e)=>Close();
        FormClosing+=(s,e)=>e.Cancel=working;
        open.Click+=(s,e)=>{try {Desktop.OpenExplorer(info.Active);} catch(Exception er){Warn(er.Message);}};
        target.TextChanged+=(s,e)=>EnableActions();
        browse.Click+=(s,e)=>ChooseFolder();
        Shown+=async (s,e)=>await RefreshState(null,null);
        use.Click+=async (s,e)=>await Confirm();
        Busy(true,"Checking SolidCraft’s approved folder…");
    }

    static void Span(TableLayoutPanel grid,Control item,int row) {
        grid.Controls.Add(item,0,row); grid.SetColumnSpan(item,2);
    }
    static Label Title(string text,int size,Color ink,bool bold=false) {
        return new Label {Text=text,UseMnemonic=false,Dock=DockStyle.Fill,AutoSize=false,
            TextAlign=ContentAlignment.MiddleLeft,Font=new Font("Segoe UI",size,bold || size==16 ? FontStyle.Bold : FontStyle.Regular),
            ForeColor=ink};
    }
    void Input(TextBox box,bool readOnly) {
        box.Multiline=true;box.WordWrap=true;box.ScrollBars=ScrollBars.Vertical;box.Dock=DockStyle.Fill;
        box.ReadOnly=readOnly;box.MaxLength=4096;box.BackColor=readOnly? Color.FromArgb(233,241,239):Color.White;
        box.ForeColor=ink;box.BorderStyle=BorderStyle.FixedSingle;
        box.AccessibleName=readOnly ? "Current save folder" : "Approved folder";
    }
    void ButtonStyle(Button b,string text) {
        b.Text=text;b.Anchor=AnchorStyles.Right;b.Size=new Size(Px(104),Px(38));b.ForeColor=ink;
        b.BackColor=Color.White;b.FlatStyle=FlatStyle.Flat;b.FlatAppearance.BorderColor=Color.FromArgb(178,198,195);
    }
    void Warn(string m) {MessageBox.Show(this,m,"WindCraft",MessageBoxButtons.OK,MessageBoxIcon.Warning);}
    void EnableActions() {
        target.Enabled=browse.Enabled=!working && info!=null;
        close.Enabled=!working;
        open.Enabled=!working && info!=null && info.CanOpen && Directory.Exists(info.Active);
        use.Enabled=!working && info!=null && target.Text.Length!=0;
        if (use.Enabled) try {use.Enabled=!info.IsSet(Local.PathName(target.Text));} catch(Exception){}
        use.BackColor=use.Enabled ? accent : Color.FromArgb(224,231,233);
        use.ForeColor=use.Enabled ? Color.White : muted;
        UseWaitCursor=working;
    }
    void Busy(bool busy,string notice) {
        working=busy;message.Text=notice;EnableActions();
    }
    void ChooseFolder() {
        string first=info.Root;
        try {first=Local.Folder(target.Text);} catch(Exception) {}
        using (var pick=new FolderBrowserDialog {SelectedPath=first,ShowNewFolderButton=true,
            Description="Choose the folder for future WindCraft saves. Existing files stay where they are."}) {
            if (pick.ShowDialog(this)!=DialogResult.OK) return;
            target.Text=pick.SelectedPath;
        }
    }

    async Task Confirm()
    {
        try {
            string folder=Local.PlateFolder(target.Text);
            bool same=Local.Names.Equals(folder,info.Root);
            if (!same) Local.Require(store.Available, Store.Missing);
            string question=same
                ? "Use the folder already approved in SolidCraft for future WindCraft saves?"
                : "Give WindCraft write-only access to the new folder instead of the current one?\n\n"+
                  "SolidCraft will reapply the same WindCraft "+Build.Version+" package and remove its old folder permission.";
            var answer=MessageBox.Show(this,question+"\n\nCurrent approval\n"+info.Root+"\n\nNew save folder\n"+
                        folder+"\n\nExisting files will stay where they are.","Confirm WindCraft folder",
                        MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2);
            if (answer==DialogResult.Yes) await RefreshState(info,folder);
        } catch(Exception error){Warn(error.Message);}
    }

    internal void Present(Snapshot value,bool changed)
    {
        info=value;
        current.Text=info.Active;
        target.Text=info.Root;
        string note=changed ? "Saved. Close and reopen Export plates in SolidCraft to see this location."
            : info.RelativeSave!=null ? "Open shows your current saves. Use this folder switches future saves to the approved folder below and enables Browse in Export plates."
            : !info.Synced ? "Choose Use this folder to show the full path and enable Browse in Export plates."
            : !store.Available ? Store.Missing
            : "Choose a local folder for future saves. WindCraft gets write access only there and in its subfolders. Your existing projects stay in place.";
        Busy(false,note);
    }

    async Task RefreshState(Snapshot before,string path)
    {
        Busy(true,before==null ? "Checking SolidCraft’s approved folder…" : "Updating WindCraft and checking the new folder…");
        try {
            var value=await Task.Run(()=>before==null ? store.Read() : store.Change(before,path));
            Present(value,before!=null);
        } catch(Exception e) {
            info=null;target.Clear();current.Clear();
            Busy(false,"Check the message and reopen the folder tool.");
            Warn(e.Message);
        }
    }
}
