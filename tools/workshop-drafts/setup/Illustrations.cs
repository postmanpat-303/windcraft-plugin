using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.IO;
using System.Windows.Forms;

namespace WindCraft
{
    // All drawings show examples. Real browser controls stay in the browser.
    internal static class Artwork
    {
        internal static readonly Color Ink=Color.FromArgb(21,54,51), Teal=Color.FromArgb(11,94,77),
            Quiet=Color.FromArgb(64,93,85), Mint=Color.FromArgb(226,241,233),
            Ruler=Color.FromArgb(213,226,217), Pine=Color.FromArgb(12,56,52),
            Gold=Color.FromArgb(255,195,77), Snow=Color.FromArgb(248,249,245);

        internal static void Flower(Graphics g,float x,float y,float width)
        {
            var state=g.Save();
            g.SmoothingMode=SmoothingMode.AntiAlias;
            g.TranslateTransform(x+width/2,y+width/2);
            g.ScaleTransform(width/64f,width/64f);
            using(var petal=new SolidBrush(Gold))
            using(var center=new SolidBrush(Pine)){
                for(int i=0;i<8;i++){g.FillEllipse(petal,-6,-31,12,24);g.RotateTransform(45);}
                g.FillEllipse(center,-12,-12,24,24);
                g.FillEllipse(Brushes.White,-6,-6,12,12);
            }
            g.Restore(state);
        }
        internal static void Box(Graphics g,Color c,int x,int y,int w,int h,int r)
        {
            using(var path=new GraphicsPath())
            using(var brush=new SolidBrush(c)){
                int d=r*2;
                path.AddArc(x,y,d,d,180,90);path.AddArc(x+w-d,y,d,d,270,90);
                path.AddArc(x+w-d,y+h-d,d,d,0,90);path.AddArc(x,y+h-d,d,d,90,90);
                path.CloseFigure();g.FillPath(brush,path);
            }
        }
        internal static void Text(Graphics g,string value,int x,int y,int size,Color colour,bool bold=false)
        {
            using(var font=new Font("Segoe UI",size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel))
            using(var brush=new SolidBrush(colour))
                g.DrawString(value,font,brush,x,y,StringFormat.GenericTypographic);
        }
        internal static void Draw(Graphics g,int step,string address)
        {
            g.SmoothingMode=SmoothingMode.AntiAlias;
            g.TextRenderingHint=TextRenderingHint.AntiAliasGridFit;
            const int w=672,h=150;
            Box(g,Mint,0,0,w,h,15);
            if(step==0){
                using(var stream=typeof(Artwork).Assembly.GetManifestResourceStream("Smiley.png"))
                using(var image=Image.FromStream(stream)){
                    g.InterpolationMode=InterpolationMode.HighQualityBicubic;
                    g.DrawImage(image,16,15,120,120);
                }
                Text(g,"Acid Smiley",154,28,21,Ink,true);
                Text(g,"Workshop.txt",155,62,15,Quiet);
                Text(g,"from your vane pack",155,84,15,Quiet);
                using(var pen=new Pen(Teal,2.4f)){
                    pen.EndCap=LineCap.ArrowAnchor;
                    g.DrawLine(pen,305,74,341,74);
                }
                Box(g,Color.White,356,12,302,126,10);
                string[] fields={"Name","Summary","Description","Tags"};
                int[] lengths={111,146,153,95};
                for(int i=0;i<4;i++){
                    int y=24+27*i;
                    Text(g,fields[i],373,y,15,Ink,true);
                    Box(g,i==3?Gold:Color.FromArgb(165,207,187),482,y+6,lengths[i],7,3);
                }
                return;
            }
            if(step==1){
                Box(g,Color.White,16,12,640,126,12);
                Box(g,Snow,30,24,612,28,12);
                Text(g,address,46,27,15,Quiet);
                Text(g,"Extensions",41,66,21,Ink,true);
                Box(g,Mint,375,62,247,40,18);
                Text(g,"Developer mode",396,71,16,Teal,true);
                Box(g,Teal,558,70,44,24,12);
                g.FillEllipse(Brushes.White,581,73,18,18);
                Text(g,"Turn it on to see Load unpacked.",42,101,15,Quiet);
                return;
            }
            if(step==2){
                Box(g,Color.White,16,12,640,126,12);
                Box(g,Teal,34,27,163,43,9);
                Text(g,"Load unpacked",53,38,16,Color.White,true);
                Text(g,"Choose the folder",34,90,15,Quiet,true);
                Box(g,Ruler,223,25,412,95,8);
                Box(g,Snow,224,26,410,93,8);
                Box(g,Color.FromArgb(239,176,48),241,44,26,13,3);
                Box(g,Gold,241,50,53,33,4);
                Text(g,"1.1.0",305,49,21,Ink,true);
                Text(g,"Contains manifest.json",241,89,14,Quiet);
                Box(g,Teal,471,74,148,34,8);
                Text(g,"Select Folder",495,81,15,Color.White,true);
                return;
            }
            Box(g,Color.White,16,12,640,126,12);
            Text(g,"Upload a model",39,25,19,Ink,true);
            Box(g,Teal,38,61,216,40,7);
            Text(g,"Share a WindCraft vane",56,71,16,Color.White,true);
            Text(g,"Name",40,108,14,Quiet,true);
            Text(g,"Appears above Name",314,61,17,Teal,true);
            Text(g,"on the Workshop form",314,84,15,Quiet);
            using(var pen=new Pen(Teal,2.4f)){
                pen.EndCap=LineCap.ArrowAnchor;
                g.DrawLine(pen,302,80,265,80);
            }
        }
    }

    internal sealed class Diagram:Control
    {
        readonly int step;
        readonly string address;
        internal Diagram(int page,string manager)
        {
            step=page;address=manager;
            DoubleBuffered=true;TabStop=false;
            AccessibleRole=AccessibleRole.Graphic;
            AccessibleName=new[]{
                "A vane pack supplies Name, Summary, Description and Tags.",
                "Extensions page with the Developer mode switch on.",
                "Choose the 1.1.0 folder containing manifest.json.",
                "Share a WindCraft vane appears above Name on Upload a model."
            }[step];
        }
        protected override void OnPaint(PaintEventArgs e)
        {
            e.Graphics.ScaleTransform(Width/672f,Height/150f);
            Artwork.Draw(e.Graphics,step,address);
        }
    }
}
