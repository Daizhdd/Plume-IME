using System;
using System.Runtime.InteropServices;
public class SuyanClassTest {
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode)] static extern IntPtr LoadLibrary(string name);
  [DllImport("kernel32.dll", CharSet=CharSet.Ansi,ExactSpelling=true)] static extern IntPtr GetProcAddress(IntPtr h,string name);
  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  delegate int GetClass(ref Guid c, ref Guid i, out IntPtr v);
  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  delegate int Create(IntPtr factory, IntPtr outer, ref Guid i,out IntPtr v);
  public static void Check(string name){
    IntPtr h=LoadLibrary(name);
    if(h==IntPtr.Zero)throw new Exception("LoadLibrary");
    var get=(GetClass)Marshal.GetDelegateForFunctionPointer(GetProcAddress(h,"DllGetClassObject"),typeof(GetClass));
    Guid c=new Guid("31B6E4A0-D18B-4BE2-B733-5184EE1D1023");
    Guid f=new Guid("00000001-0000-0000-C000-000000000046");
    Guid t=new Guid("aa80e7f7-2021-11d2-93e0-0060b067b86e");
    Guid keys=new Guid("aa80e7f5-2021-11d2-93e0-0060b067b86e");
    IntPtr factory,service,events;
    Marshal.ThrowExceptionForHR(get(ref c,ref f,out factory));
    var create=(Create)Marshal.GetDelegateForFunctionPointer(Marshal.ReadIntPtr(Marshal.ReadIntPtr(factory),IntPtr.Size*3),typeof(Create));
    Marshal.ThrowExceptionForHR(create(factory,IntPtr.Zero,ref t,out service));
    Marshal.ThrowExceptionForHR(Marshal.QueryInterface(service,ref keys,out events));
    Marshal.Release(events);Marshal.Release(service);Marshal.Release(factory);
    Console.WriteLine("{0}-bit ITfTextInputProcessor and ITfKeyEventSink created",IntPtr.Size*8);
  }
}
