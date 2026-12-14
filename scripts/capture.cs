using System;
using System.Runtime.InteropServices;
public static class SuyanCapture {
 [DllImport("user32.dll")] static extern bool EnumWindows(Visitor f, IntPtr l);
 delegate bool Visitor(IntPtr h, IntPtr l);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out Rect r);
 [StructLayout(LayoutKind.Sequential)] public struct Rect { public int l,t,r,b; }
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc,uint flags);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr h,uint msg, IntPtr w, IntPtr l);
 [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int mode); [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr value); public static IntPtr Window(int pid){
  IntPtr found=IntPtr.Zero;
  EnumWindows((h,l)=>{uint id; GetWindowThreadProcessId(h,out id);
      Rect r;
      if(id==pid&&GetWindowRect(h,out r)&&r.r-r.l>45 && r.b-r.t>16){found=h;return false;}return true;
  },IntPtr.Zero);return found;
 }
}



