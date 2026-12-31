// Build the executable's icon from the same sunflower used by the wizard.
using System;
using System.IO;
using System.Drawing;
using System.Drawing.Imaging;
using System.Collections.Generic;

namespace WindCraft
{
    internal static class SetupIcon
    {
        static void Main(string[] args)
        {
            int[] sizes={16,24,32,48,64,128,256};
            var images=new List<byte[]>();
            foreach(int n in sizes){
                using(var bitmap=new Bitmap(n,n,PixelFormat.Format32bppArgb))
                using(var g=Graphics.FromImage(bitmap))
                using(var png=new MemoryStream()){
                    Artwork.Flower(g,0,0,n);
                    bitmap.Save(png,ImageFormat.Png);
                    images.Add(png.ToArray());
                }
            }
            using(var output=new BinaryWriter(File.Create(args[0]))){
                output.Write((ushort)0);output.Write((ushort)1);output.Write((ushort)sizes.Length);
                int offset=6+16*sizes.Length;
                for(int i=0;i<sizes.Length;i++){
                    byte s=(byte)(sizes[i]%256);
                    output.Write(s);output.Write(s);output.Write((ushort)0);
                    output.Write((ushort)1);output.Write((ushort)32);
                    output.Write(images[i].Length);output.Write(offset);offset+=images[i].Length;
                }
                foreach(byte[] data in images)output.Write(data);
            }
        }
    }
}
