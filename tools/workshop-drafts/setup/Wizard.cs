using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Reflection;
using System.Windows.Forms;
using A=WindCraft.Artwork;

[assembly: AssemblyTitle("WindCraft Workshop drafts setup")]
[assembly: AssemblyProduct("WindCraft Workshop drafts")]
[assembly: AssemblyCompany("WindCraft")]
[assembly: AssemblyVersion("1.1.0.0")]
[assembly: AssemblyFileVersion("1.1.0.0")]

namespace WindCraft
{
    internal static class App
    {
        internal const string Publish="https://workshop.solidcraft.io/publish";
        internal const string Draft="https://postmanpat-303.github.io/windcraft-plugin/share/";
        internal static readonly string[] Names={"Brave","Chrome","Edge"};
        internal static readonly string[] Managers={"brave://extensions/","chrome://extensions/","edge://extensions/"};

        // Use only fixed application locations for an optional, explicit web
        // navigation. Never invoke a browser with extension or profile flags.
        internal static string Browser(int which)
        {
            string rel=new[]{@"BraveSoftware\Brave-Browser\Application\brave.exe",
                @"Google\Chrome\Application\chrome.exe",@"Microsoft\Edge\Application\msedge.exe"}[which];
            foreach(var kind in new[]{Environment.SpecialFolder.ProgramFiles,Environment.SpecialFolder.ProgramFilesX86}) {
                string root=Environment.GetFolderPath(kind);
                if(root.Length==0)continue;
                string path=Path.Combine(root,rel);
                if(File.Exists(path))return path;
            }
            return null;
        }
        internal static void Open(int which,string url)
        {
            if(url!=Publish && url!=Draft)throw new ArgumentException("Unknown page.");
            string browser=Browser(which);
            if(browser==null && url==Publish)
                throw new IOException("Open this address in the browser you chose.\r\n\r\n"+url);
            using(Process.Start(browser!=null
                ?new ProcessStartInfo(browser,url){UseShellExecute=false,WorkingDirectory=Path.GetDirectoryName(browser)}
                :new ProcessStartInfo(url){UseShellExecute=true})){}
        }
        [STAThread] static void Main()
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            int choice=0;
            for(int i=0;i<Names.Length;i++)if(Browser(i)!=null){choice=i;break;}
            using(var wizard=new Wizard(Payload.IsReady,Payload.Install,
                text=>Clipboard.SetText(text,TextDataFormat.UnicodeText),Open,choice))
                Application.Run(wizard);
        }
    }

    internal sealed class Wizard:Form
    {
        readonly Func<bool> ready;
        readonly Func<string> install;
        readonly Action<string> copy;
        readonly Action<int,string> open;
        readonly float zoom;
        readonly bool high=SystemInformation.HighContrast;
        string folder;
        int choice,page;
        const int W=744,H=600;
        Color Page {get{return high?SystemColors.Window:A.Snow;}}
        Color Ink {get{return high?SystemColors.WindowText:A.Ink;}}
        Color Muted {get{return high?SystemColors.WindowText:A.Quiet;}}
        Color ActionColour {get{return high?SystemColors.Highlight:A.Teal;}}
        Color OnAction {get{return high?SystemColors.HighlightText:Color.White;}}
        string BrowserName {get{return App.Names[choice];}}
        internal Wizard(Func<bool> isReady,Func<string> installFiles,Action<string> copyText,
                        Action<int,string> openWeb,int browser,float testScale=0)
        {
            ready=isReady;install=installFiles;copy=copyText;open=openWeb;choice=browser;
            StartPosition=FormStartPosition.CenterScreen;
            Text="WindCraft Workshop drafts · Setup";
            AccessibleName=Text;
            AutoScaleMode=AutoScaleMode.None;
            FormBorderStyle=FormBorderStyle.FixedSingle;
            MaximizeBox=false;
            BackColor=Page;
            DoubleBuffered=true;
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            var area=Screen.FromPoint(Cursor.Position).WorkingArea;
            using(var g=CreateGraphics())zoom=testScale>0?testScale:
                Math.Min(g.DpiX/96f,Math.Min((area.Height-74f)/H,(area.Width-32f)/W));
            ClientSize=new Size(Px(W),Px(H));
            ShowPage(0);
        }
        int Px(float n){return (int)Math.Round(zoom*n);}
        Font Face(float size,bool bold=false){return new Font("Segoe UI",size*zoom,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel);}
        T Add<T>(T c,string id,int x,int y,int w,int h) where T:Control
        {
            c.Name=id;c.SetBounds(Px(x),Px(y),Px(w),Px(h));c.TabIndex=Controls.Count;
            Controls.Add(c);
            return c;
        }
        Label Caption(string id,string text,int y,int h,float size=16,bool bold=false)
        {
            return Add(new Label{Text=text,UseMnemonic=false,BackColor=Page,ForeColor=bold?Ink:Muted,
                Font=Face(size,bold),AutoSize=false,TextAlign=ContentAlignment.TopLeft},id,36,y,672,h);
        }
        Button ButtonAt(string id,string label,int x,int y,int w,bool primary,Action click)
        {
            var b=Add(new Button{Text=label,FlatStyle=FlatStyle.Flat,UseVisualStyleBackColor=false,
                BackColor=primary?ActionColour:(high?Page:Color.White),ForeColor=primary?OnAction:Ink,
                Font=Face(15,true),Cursor=Cursors.Hand},id,x,y,w,42);
            b.FlatAppearance.BorderSize=primary?0:1;
            b.FlatAppearance.BorderColor=high?Ink:Color.FromArgb(188,210,197);
            b.Click+=(sender,e)=>click();
            return b;
        }
        void Alert(string description)
        {
            MessageBox.Show(this,description,"WindCraft Workshop drafts",MessageBoxButtons.OK,MessageBoxIcon.Information);
        }
        void Visit(string url)
        {
            try{open(choice,url);}
            catch(Exception){Alert("Copy this address into "+BrowserName+".\r\n\r\n"+url);}
        }
        void TextToCopy(string value,string label,int y)
        {
            var line=Add(new TextBox{ReadOnly=true,BorderStyle=BorderStyle.FixedSingle,
                Text=value,BackColor=high?Page:Color.White,ForeColor=Ink,Font=Face(16),AccessibleName=label},
                "address",36,y+6,484,35);
            line.Select(0,0);
            ButtonAt("copy",label,532,y,176,true,()=>{
                try{
                    copy(value);
                    Controls["copy"].Text="Copied  ✓";
                    Controls["copy"].AccessibleName=label+". Copied";
                }catch(Exception){
                    line.Select();line.SelectAll();
                    Alert("The clipboard was busy. Press Ctrl+C to copy the selected text.");
                }
            });
        }
        void SelectBrowser(int n)
        {
            choice=n;
            for(int i=0;i<3;i++){
                var b=(RadioButton)Controls["browser"+i];
                b.BackColor=i==n?ActionColour:(high?Page:Color.White);
                b.ForeColor=i==n?OnAction:Ink;
            }
        }
        void FirstPage()
        {
            Caption("title","Share a WindCraft tail vane",88,42,29,true);
            Caption("intro","This optional extension fills four fields on SolidCraft Workshop. You review the text, attach the files and decide when to publish.",141,52);
            Add(new Diagram(0,""),"drawing",36,201,672,150);
            Caption("choose","Which browser do you use for Workshop?",373,28,17,true);
            for(int i=0;i<3;i++){
                int n=i;
                var b=Add(new RadioButton{Appearance=Appearance.Button,FlatStyle=FlatStyle.Flat,
                    TextAlign=ContentAlignment.MiddleCenter,Text=App.Names[n],Cursor=Cursors.Hand,
                    Font=Face(15,true),UseVisualStyleBackColor=false},"browser"+n,36+228*n,410,216,42);
                b.FlatAppearance.BorderColor=high?Ink:Color.FromArgb(187,207,197);
                b.FlatAppearance.CheckedBackColor=ActionColour;
                b.CheckedChanged+=(s,e)=>{if(b.Checked)SelectBrowser(n);};
            }
            ((RadioButton)Controls["browser"+choice]).Checked=true;
            bool exists=ready();
            Caption("note",exists
                ?"Your verified 1.1.0 folder is ready. Continue to load it in your browser. If 1.1.0 is already active there, you can close Setup."
                :"Setup saves four files in your Windows account. You choose Load unpacked in your browser. No browser settings change automatically.",468,50,15);
            ButtonAt("web","Use without installing",36,541,206,false,()=>Visit(App.Draft));
            ButtonAt("next",exists?"Use existing folder":"Prepare folder",488,541,220,true,()=>{
                try{folder=install();ShowPage(1);}
                catch(Exception e){Alert("Setup could not prepare the folder.\r\n\r\n"+e.Message+
                    "\r\n\r\nYou can use the copy-and-paste version without installing.");}
            });
        }
        void ExtensionsPage()
        {
            string manager=App.Managers[choice];
            Caption("title","Open Extensions in "+BrowserName,88,42,29,true);
            Caption("intro","Copy this address. In "+BrowserName+", open a new tab, paste it in the address bar and press Enter.",139,49);
            TextToCopy(manager,"Copy address",190);
            Add(new Diagram(1,manager),"drawing",36,249,672,150);
            Caption("guide","Turn on Developer mode and keep the Extensions tab open. If you see WindCraft Workshop drafts 1.0, save your draft and turn off that older copy.",413,64,16);
            Caption("note","If your browser blocks Developer mode, use the copy-and-paste version instead.",479,42,14);
            ButtonAt("web","Use without installing",168,541,206,false,()=>Visit(App.Draft));
            ButtonAt("next","Next · Load folder",488,541,220,true,()=>ShowPage(2));
        }
        void FolderPage()
        {
            Caption("title","Load the helper in "+BrowserName,88,42,29,true);
            Caption("intro","Copy this folder path. Return to the Extensions tab and choose Load unpacked.",139,48);
            TextToCopy(folder,"Copy folder path",190);
            Add(new Diagram(2,""),"drawing",36,249,672,150);
            Caption("guide","In the folder picker, press Ctrl+L, paste the path and press Enter. Choose Select Folder. Keep the 1.1.0 folder in place.",413,64);
            Caption("note","Look for WindCraft Workshop drafts 1.1.0 in Extensions before continuing.",479,42,14,true);
            ButtonAt("next","Next · Check button",488,541,220,true,()=>ShowPage(3));
        }
        void LastPage()
        {
            Caption("title","Check for the Workshop button",88,42,29,true);
            Caption("intro","Visit Workshop in a new "+BrowserName+" tab and sign in. Choose Upload a model. Look above Name for Share a WindCraft vane.",139,48);
            TextToCopy(App.Publish,"Copy link",190);
            Add(new Diagram(3,""),"drawing",36,249,672,150);
            Caption("guide","In SolidCraft, choose Model → Share to community → Prepare files. Back in the browser, choose your Workshop.txt or vane ZIP, then review and press Fill Workshop draft.",413,71);
            Caption("note","Missing button? Save any edits, check the extension is on and open a fresh tab.",484,38,14);
            ButtonAt("done","Close setup",170,541,145,false,Close);
            ButtonAt("visit","Open Workshop in "+BrowserName,427,541,281,true,()=>Visit(App.Publish));
        }
        void ShowPage(int n)
        {
            page=n;
            SuspendLayout();
            while(Controls.Count>0)Controls[0].Dispose();
            if(n!=0)ButtonAt("back","Back",36,541,118,false,()=>ShowPage(n-1));
            if(n==0)FirstPage();
            if(n==1)ExtensionsPage();
            if(n==2)FolderPage();
            if(n==3)LastPage();
            foreach(Control c in Controls)if(c is Button && c.Name!="back")c.TabIndex+=4;
            if(n!=0){Controls["back"].TabIndex=80;Controls["copy"].TabIndex=0;}
            if(Controls["next"]!=null)Controls["next"].TabIndex=85;
            ActiveControl=n==0?Controls["browser"+choice]:Controls["copy"];
            ResumeLayout(true);
            Invalidate(true);
        }
        protected override bool ProcessCmdKey(ref Message msg,Keys keyData)
        {
            if(keyData==Keys.Escape){Close();return true;}
            return base.ProcessCmdKey(ref msg,keyData);
        }
        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            var state=g.Save();
            g.ScaleTransform(zoom,zoom);
            using(var brush=new SolidBrush(A.Pine))g.FillRectangle(brush,0,0,W,68);
            A.Flower(g,32,14,40);
            A.Text(g,"WindCraft",86,17,23,Color.White,true);
            A.Text(g,"Workshop drafts   /   1.1.0",222,23,15,A.Mint);
            A.Text(g,"STEP  "+(page+1)+"  /  4",603,24,14,A.Gold,true);
            for(int i=0;i<4;i++)using(var brush=new SolidBrush(i<=page?A.Gold:A.Ruler))
                g.FillRectangle(brush,i*186,68,185,4);
            using(var p=new Pen(high?Ink:A.Ruler))g.DrawLine(p,0,522,W,522);
            g.Restore(state);
        }
    }
}
