// Render the four windows without opening a browser, using a real clipboard
// or writing to the user's application data. See PayloadTests.cs for file I/O.
using System;
using System.IO;
using System.Drawing;
using System.Drawing.Imaging;
using System.Windows.Forms;
using WindCraft;

internal static class WizardTests
{
    static void Check(bool condition,string text)
    {
        if(!condition)throw new Exception(text);
    }
    const string Demo=@"C:\Users\Maker\AppData\Local\WindCraft\Workshop drafts\1.1.0";
    static void Click(Form w,string id){((Button)w.Controls[id]).PerformClick();Application.DoEvents();}
    static void Snap(Form w,string path)
    {
        Application.DoEvents();
        foreach(Control c in w.Controls){
            Check(w.ClientRectangle.Contains(c.Bounds),c.Name+" leaves the form.");
            if(c is Label){
                int height=TextRenderer.MeasureText(c.Text,c.Font,new Size(c.Width,10000),
                    TextFormatFlags.WordBreak|TextFormatFlags.NoPrefix|TextFormatFlags.TextBoxControl).Height;
                if(height>c.Height+1)throw new Exception(c.Name+" "+c.Text+" clips "+height+"/"+c.Height);
            }
            if(c is ButtonBase){
                int width=TextRenderer.MeasureText(c.Text,c.Font).Width;
                Check(width<=c.Width-4,"Button "+c.Text+" at "+c.Width+" needs "+width);
            }
            foreach(Control other in w.Controls)if(other!=c)
                Check(!c.Bounds.IntersectsWith(other.Bounds),c.Name+" overlaps "+other.Name);
        }
        if(path!=null)using(var image=new Bitmap(w.Width,w.Height)){
            w.DrawToBitmap(image,new Rectangle(Point.Empty,w.Size));
            image.Save(path,ImageFormat.Png);
        }
    }
    [STAThread] static void Main(string[] args)
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        var dest=Path.GetFullPath(args[0]);
        Directory.CreateDirectory(dest);
        int checkedCount=0;
        foreach(float z in new[]{1f,1.25f,1.5f,2f,.9f})
        for(int browser=0;browser<3;browser++){
            string clipboard=null,navigation=null;
            int launches=0,installCount=0;
            bool prepared=false;int selected=-1;
            using(var w=new Wizard(()=>prepared,()=>{prepared=true;installCount++;return Demo;},
                t=>clipboard=t,(i,url)=>{launches++;navigation=url;selected=i;},(browser+1)%3,z)){
                w.ShowInTaskbar=false;
                w.StartPosition=FormStartPosition.Manual;
                w.Location=new Point(-20000,-20000);
                w.Show();Application.DoEvents();
                var choice=(RadioButton)w.Controls["browser"+browser];
                choice.Checked=true;choice.Select();
                Func<int,string> file=i=>z==1?Path.Combine(dest,App.Names[browser]+"-"+i+".png"):null;
                Snap(w,file(1));
                Check(installCount==0&&clipboard==null&&launches==0,"Start is read-only");
                Click(w,"web");Check(navigation==App.Draft&&selected==browser&&installCount==0,"Standalone");
                Click(w,"next");Check(installCount==1&&clipboard==null&&launches==1,"Folder step");
                Snap(w,file(2));
                Click(w,"copy");Check(clipboard==App.Managers[browser],"Address");
                Click(w,"back");Check(w.Controls["next"].Text=="Use existing folder","Reuse");
                Snap(w,null);
                Click(w,"next");Click(w,"next");
                Snap(w,file(3));
                Click(w,"copy");Check(clipboard==Demo,"Folder copy");
                Click(w,"next");Snap(w,file(4));
                Check(launches==1&&installCount==2,"No unintended launches");
                Click(w,"back");Click(w,"next");Click(w,"copy");
                Check(clipboard==App.Publish,"Workshop copy");
                Click(w,"visit");Check(launches==2&&navigation==App.Publish&&selected==browser,"Only on request");
                Click(w,"done");Check(w.IsDisposed,"Closed");
                checkedCount++;
            }
        }
        Console.WriteLine("Passed "+checkedCount+" wizard runs for 3 browsers at 5 scales. No external actions.");
    }
}
