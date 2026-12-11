// rust2-std's C# runtime, the NuGet package Rust2.Std: what every rust2 export's generated C#
// shares, whatever its prefix, so two exports in one program agree on its types. It holds the
// C structs of std.h, the handles objects own, text, bytes, and Rust's other std values as C#
// holds them exactly, the callbacks Rust calls into C#, and the source a Rust future's
// `ValueTask` completes from. It names no export's C function: a buffer frees and shares
// through its owner's vtable, and what only an export's library can do, such as draining a
// closing handle's calls, an object's class does. Compiled once for .NET Standard 2.1, whose
// callbacks are kept delegates, as Unity's IL2CPP needs, and once for .NET 10, with `NET`
// defined, whose are `UnmanagedCallersOnly` methods.

#nullable enable
#pragma warning disable CS1591, CS8500, CS0649

namespace Rust2.Std
{
using System;
using System.Buffers;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Threading.Tasks.Sources;
using static global::Rust2.Std.Ffi;

/// What generated bindings call: std.h's structs and the runtime's helpers over them. Only
/// rust2-ffi's generated C# may use it, since a call it does not make can break what Rust relies
/// on. Within one std ABI it only grows, as a binding takes any later patch of its line.
[EditorBrowsable(EditorBrowsableState.Never)]
public static unsafe partial class Ffi
{
	/// The std ABI this runtime holds the types of, which every export's library must have:
	/// read, not inlined, by a binding, so it checks the assembly it runs with.
	public static readonly uint Abi = 2;

	/// `std_buf`: bytes Rust owns, or a view of the caller's.
	[StructLayout(LayoutKind.Sequential)]
	public struct Buf
	{
		public byte* ptr;
		public nuint len;
		public void* owner;
	}

	/// `std_waker`.
	[StructLayout(LayoutKind.Sequential)]
	public struct CWaker
	{
		public IntPtr wake;
		public IntPtr drop;
		public void* data;
	}

	/// `std_foreign_future`: a future C# implements.
	[StructLayout(LayoutKind.Sequential)]
	public struct CForeignFuture
	{
		public IntPtr poll;
		public IntPtr free;
		public void* data;
	}

	/// `&lt;prefix&gt;_payload`: what a task C# implements produced, which Rust only holds
	/// and hands back. Every export's has this layout.
	[StructLayout(LayoutKind.Sequential)]
	public struct CPayload
	{
		public void* data;
		public IntPtr free;
		public void* tag;
	}

	/// `&lt;prefix&gt;_payload_future`: a future C# implements of a payload.
	[StructLayout(LayoutKind.Sequential)]
	public struct CPayloadFuture
	{
		public IntPtr poll;
		public IntPtr free;
		public void* data;
	}

	/// `&lt;prefix&gt;_&lt;output&gt;_future`: a future of a value, laid out alike whatever its output,
	/// whose ready poll sets the value in the slot it is lent.
	[StructLayout(LayoutKind.Sequential)]
	public struct CValueFuture
	{
		public IntPtr poll;
		public IntPtr free;
		public void* data;
	}

	/// `std_foreign_reader`: a stream C# lends Rust for a call.
	[StructLayout(LayoutKind.Sequential)]
	public struct CForeignReader
	{
		public IntPtr read;
		public IntPtr seek;
		public void* data;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CU128
	{
		public ulong lo;
		public ulong hi;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CDuration
	{
		public ulong secs;
		public uint nanos;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CIpv4Addr
	{
		public fixed byte octets[4];
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CIpv6Addr
	{
		public fixed byte octets[16];
	}

	[StructLayout(LayoutKind.Explicit)]
	public struct CIpUnion
	{
		[FieldOffset(0)] public CIpv4Addr v4;
		[FieldOffset(0)] public CIpv6Addr v6;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CIpAddr
	{
		public byte v6;
		public CIpUnion ip;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CSocketAddrV4
	{
		public CIpv4Addr ip;
		public ushort port;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CSocketAddrV6
	{
		public CIpv6Addr ip;
		public ushort port;
		public uint flowinfo;
		public uint scope_id;
	}

	[StructLayout(LayoutKind.Explicit)]
	public struct CSocketUnion
	{
		[FieldOffset(0)] public CSocketAddrV4 v4;
		[FieldOffset(0)] public CSocketAddrV6 v6;
	}

	[StructLayout(LayoutKind.Sequential)]
	public struct CSocketAddr
	{
		public byte v6;
		public CSocketUnion addr;
	}

	public const int PollPending = 0;
	public const int PollReady = 1;
	public const int PollError = 2;

	/// Whether the platform is Windows, whose paths are WTF-8.
	internal static readonly bool Windows = global::System.Runtime.InteropServices.RuntimeInformation.IsOSPlatform(global::System.Runtime.InteropServices.OSPlatform.Windows);

	/// Whether `b` is WTF-8: UTF-8 that may also hold a surrogate's code point, but never a
	/// lead surrogate's right before a trail's, which a pair's own encoding spells.
	internal static bool IsWtf8(ReadOnlySpan<byte> b)
	{
		var lead = false;
		var i = 0;
		while (i < b.Length)
		{
			var c = b[i];
			if (c < 0x80)
			{
				lead = false;
				i++;
				continue;
			}
			int n;
			byte lo = 0x80, hi = 0xBF;
			if (c >= 0xC2 && c <= 0xDF)
			{
				n = 1;
			}
			else if (c >= 0xE0 && c <= 0xEF)
			{
				n = 2;
				if (c == 0xE0)
				{
					lo = 0xA0;
				}
			}
			else if (c >= 0xF0 && c <= 0xF4)
			{
				n = 3;
				if (c == 0xF0)
				{
					lo = 0x90;
				}
				else if (c == 0xF4)
				{
					hi = 0x8F;
				}
			}
			else
			{
				return false;
			}
			if (b.Length - i <= n || b[i + 1] < lo || b[i + 1] > hi)
			{
				return false;
			}
			for (var k = 2; k <= n; k++)
			{
				if ((b[i + k] & 0xC0) != 0x80)
				{
					return false;
				}
			}
			var trail = c == 0xED && b[i + 1] >= 0xB0;
			if (lead && trail)
			{
				return false;
			}
			lead = c == 0xED && b[i + 1] >= 0xA0 && b[i + 1] <= 0xAF;
			i += n + 1;
		}
		return true;
	}

	/// Ends the process with `message`, as Rust's panic would: where no caller can take an
	/// exception, such as a callback Rust made.
	public static void Abort(string message, Exception? error = null)
	{
		Console.Error.WriteLine(error == null ? message : message + " " + error);
		Console.Error.Flush();
		Environment.FailFast(error == null ? message : message + " " + error.Message);
	}

	/// The empty view: a null pointer is `None`, so `Some` of no bytes points somewhere.
	internal static readonly byte* Empty = (byte*)Marshal.AllocHGlobal(1);

	/// A view of `bytes`, pinned by `pin`, which Rust reads during the call and never frees.
	public static Buf View(ReadOnlySpan<byte> bytes, byte* pinned) =>
		new Buf { ptr = bytes.Length == 0 ? Empty : pinned, len = (nuint)bytes.Length, owner = null };

	/// A view of `bytes`, which `arena` keeps pinned until the call returns.
	public static Buf View(ReadOnlyMemory<byte> bytes, Arena arena)
	{
		if (bytes.Length == 0)
		{
			return new Buf { ptr = Empty, len = 0, owner = null };
		}
		var pin = bytes.Pin();
		arena.Add(pin);
		return new Buf { ptr = (byte*)pin.Pointer, len = (nuint)bytes.Length, owner = null };
	}

	/// The null view, `None`.
	public static Buf None => default;

	/// The bytes of `buf`, which Rust returned: lent in place, or copied and freed up to
	/// `Bytes.Copied` of them.
	public static Bytes TakeBytes(Buf buf)
	{
		if (buf.len <= (nuint)Bytes.Copied)
		{
			return new Bytes(Take(buf));
		}
		return new Bytes(new Lease(buf).Memory);
	}

	/// The bytes of `buf`, which Rust returned: copied into C#'s memory, then freed.
	internal static byte[] Take(Buf buf)
	{
		var bytes = Copy(buf);
		Free(buf);
		return bytes;
	}

	/// Frees `buf`, which Rust returned, through its owner's vtable, whichever library made it;
	/// one with no owner holds nothing to free.
	public static void Free(Buf buf)
	{
		if (buf.owner != null)
		{
			Owner(buf)->free(buf.owner);
		}
	}

	/// The vtable of `buf`'s owner, which must have this runtime's ABI.
	static VTable* Owner(Buf buf)
	{
		var vtable = *(VTable**)buf.owner;
		if (vtable->abi != Abi)
		{
			Abort("Rust2.Std: a buffer's library has std ABI " + vtable->abi + ", and this runtime " + Abi);
		}
		return vtable;
	}

	/// The bytes `buf` views, which Rust lends for a call, copied.
	public static byte[] Copy(Buf buf)
	{
		var len = checked((int)buf.len);
		if (len == 0)
		{
			return System.Array.Empty<byte>();
		}
#if NET
		var bytes = GC.AllocateUninitializedArray<byte>(len);
#else
		var bytes = new byte[len];
#endif
		new ReadOnlySpan<byte>(buf.ptr, len).CopyTo(bytes);
		return bytes;
	}

	/// `Some` bytes of `buf`, or null for its null pointer.
	// Typed, as a bare `null` would convert to the empty bytes through `byte[]`.
	public static Bytes? OptionBytes(Buf buf) => buf.ptr == null ? (Bytes?)null : TakeBytes(buf);

	/// The text of `buf`, which Rust returned, taken.
	public static Str String(Buf buf) => new Str(Take(buf));

	public static Str? OptionString(Buf buf) => buf.ptr == null ? (Str?)null : String(buf);

	/// The text `buf` views, which Rust lends for a call, copied.
	public static Str CopyString(Buf buf) => new Str(Copy(buf));

	/// The path of `buf`, which Rust returned, taken.
	public static PathBuf Path(Buf buf) => new PathBuf(Take(buf), true);

	public static PathBuf? OptionPath(Buf buf) => buf.ptr == null ? (PathBuf?)null : Path(buf);

	/// The path `buf` views, which Rust lends for a call, copied.
	public static PathBuf CopyPath(Buf buf) => new PathBuf(Copy(buf), true);

	/// The `char` Rust returned, a Unicode scalar value.
	public static Scalar Scalar(uint value) => new Scalar(value, true);

	/// A waker Rust returned.
	public static Waker LiftWaker(CWaker waker) => new Waker(waker);

	/// The C waker of a second owner of `waker`, which Rust takes.
	public static CWaker Lower(Waker waker) => waker.Lower();

	/// A new array of `n` elements, as a generic method writes one whatever `T`'s syntax.
	public static T[] NewArray<T>(int n) => new T[n];

	/// `std_vtable`: what every owner of an owned buffer points at first.
	[StructLayout(LayoutKind.Sequential)]
	internal struct VTable
	{
		public uint abi;
		public delegate* unmanaged[Cdecl]<void*, void> free;
		public delegate* unmanaged[Cdecl]<void*, void*> share;
		public delegate* unmanaged[Cdecl]<void*, Buf> view;
	}

	/// An owner of bytes C# copied for Rust, in one block of native memory with the bytes after
	/// it: Rust frees, shares, and views it through `Copied`'s vtable from any thread, and the
	/// last of its owners to be freed frees the block.
	[StructLayout(LayoutKind.Sequential)]
	internal struct CopiedOwner
	{
		internal VTable* vtable;
		internal long owners;
		internal nuint len;
	}

	/// The vtable of the owners C# makes, which lives as long as the process.
	static readonly VTable* Copied = CopiedVTable();

	static VTable* CopiedVTable()
	{
		var vtable = (VTable*)Marshal.AllocHGlobal(sizeof(VTable));
		vtable->abi = Abi;
		vtable->free = (delegate* unmanaged[Cdecl]<void*, void>)(void*)Callbacks.CopiedFree;
		vtable->share = (delegate* unmanaged[Cdecl]<void*, void*>)(void*)Callbacks.CopiedShare;
		vtable->view = (delegate* unmanaged[Cdecl]<void*, Buf>)(void*)Callbacks.CopiedView;
		return vtable;
	}

	/// A buffer Rust owns, holding a copy of `bytes` in this runtime's own owner: what the
	/// runtime hands Rust, which knows no export's `buf_copy`.
	internal static Buf Owned(ReadOnlySpan<byte> bytes)
	{
		// At least one byte, so that even an empty buffer's pointer is not null, which is None.
		var owner = (CopiedOwner*)Marshal.AllocHGlobal(sizeof(CopiedOwner) + Math.Max(bytes.Length, 1));
		owner->vtable = Copied;
		owner->owners = 1;
		owner->len = (nuint)bytes.Length;
		var data = (byte*)(owner + 1);
		bytes.CopyTo(new Span<byte>(data, bytes.Length));
		return new Buf { ptr = data, len = (nuint)bytes.Length, owner = owner };
	}

	/// An export's `buf_copy`: an owned copy of a view, in a buffer Rust frees without calling
	/// back into C# and takes as a `Vec` without a second copy.
	public delegate Buf BufCopy(Buf view);

	/// A buffer Rust owns, holding a copy of `bytes` that `copy` made: what a callback hands Rust.
	public static Buf Owned(ReadOnlySpan<byte> bytes, BufCopy copy)
	{
		fixed (byte* p = bytes)
		{
			return copy(View(bytes, p));
		}
	}

	/// As `Owned`, read with no view taken, so the collector still frees a lend no one viewed.
	public static Buf OwnedBytes(Bytes bytes, BufCopy copy)
	{
		var lease = bytes.Enter(out var span);
		try
		{
			return Owned(span, copy);
		}
		finally
		{
			lease?.Exit();
		}
	}

	/// A buffer Rust owns, holding `text`'s message: what a failed callback hands Rust.
	public static Buf Message(string text) => Owned(System.Text.Encoding.UTF8.GetBytes(text));

	public static CU128 U128(U128 v) => new CU128 { lo = v.Low, hi = v.High };

	public static U128 U128(CU128 c) => new U128(c.hi, c.lo);

	/// An `i128` crosses as the bits of a `u128`.
	public static CU128 I128(I128 v) => new CU128 { lo = v.Low, hi = unchecked((ulong)v.High) };

	public static I128 I128(CU128 c) => new I128(unchecked((long)c.hi), c.lo);

	/// `items`, throwing an `ArgumentException` unless it holds exactly `n`, as the Rust
	/// `[T; N]` it converts to does.
	public static T[] Sized<T>(T[] items, int n)
	{
		if (items.Length != n)
		{
			throw new ArgumentException("a [T; " + n + "] holds exactly " + n + " items, not " + items.Length, nameof(items));
		}
		return items;
	}

	public static CDuration Duration(Duration d) => new CDuration { secs = d.Secs, nanos = d.Nanos };

	public static Duration Duration(CDuration c) => new Duration(c.secs, c.nanos);

	public static CIpv4Addr Addr(Ipv4Addr a)
	{
		var c = default(CIpv4Addr);
		for (var k = 0; k < 4; k++)
		{
			c.octets[k] = unchecked((byte)(a.Bits >> (24 - 8 * k)));
		}
		return c;
	}

	public static Ipv4Addr Addr(CIpv4Addr c)
	{
		uint bits = 0;
		for (var k = 0; k < 4; k++)
		{
			bits = bits << 8 | c.octets[k];
		}
		return new Ipv4Addr(bits);
	}

	public static CIpv6Addr Addr(Ipv6Addr a)
	{
		var c = default(CIpv6Addr);
		for (var k = 0; k < 16; k++)
		{
			c.octets[k] = a[k];
		}
		return c;
	}

	public static Ipv6Addr Addr(CIpv6Addr c)
	{
		var octets = new byte[16];
		for (var k = 0; k < 16; k++)
		{
			octets[k] = c.octets[k];
		}
		return new Ipv6Addr(octets);
	}

	public static CIpAddr Addr(IpAddr a)
	{
		var c = default(CIpAddr);
		if (a.V6 is Ipv6Addr v6)
		{
			c.v6 = 1;
			c.ip.v6 = Addr(v6);
		}
		else
		{
			c.ip.v4 = Addr(a.V4!.Value);
		}
		return c;
	}

	public static IpAddr Addr(CIpAddr c) => c.v6 != 0 ? new IpAddr(Addr(c.ip.v6)) : new IpAddr(Addr(c.ip.v4));

	public static CSocketAddrV4 Addr(SocketAddrV4 a) => new CSocketAddrV4 { ip = Addr(a.Ip), port = a.Port };

	public static SocketAddrV4 Addr(CSocketAddrV4 c) => new SocketAddrV4(Addr(c.ip), c.port);

	public static CSocketAddrV6 Addr(SocketAddrV6 a) =>
		new CSocketAddrV6 { ip = Addr(a.Ip), port = a.Port, flowinfo = a.FlowInfo, scope_id = a.ScopeId };

	public static SocketAddrV6 Addr(CSocketAddrV6 c) => new SocketAddrV6(Addr(c.ip), c.port, c.flowinfo, c.scope_id);

	public static CSocketAddr Addr(SocketAddr a)
	{
		var c = default(CSocketAddr);
		if (a.V6 is SocketAddrV6 v6)
		{
			c.v6 = 1;
			c.addr.v6 = Addr(v6);
		}
		else
		{
			c.addr.v4 = Addr(a.V4!.Value);
		}
		return c;
	}

	public static SocketAddr Addr(CSocketAddr c) =>
		c.v6 != 0 ? new SocketAddr(Addr(c.addr.v6)) : new SocketAddr(Addr(c.addr.v4));

	/// An array of `len` C values Rust reads for the call, which `arena` frees once it returns.
	public static T* Array<T>(int len, Arena arena) where T : unmanaged
	{
		if (len == 0)
		{
			return (T*)Empty;
		}
		var p = (T*)Marshal.AllocHGlobal(checked(len * sizeof(T)));
		arena.Add(p);
		return p;
	}

	/// The handle of each object in `items`, which the call borrows or takes, in an array
	/// `arena` frees.
	public static IntPtr* Handles<T>(T[] items, Arena arena, bool take) where T : RustObject
	{
		var p = Array<IntPtr>(items.Length, arena);
		for (var k = 0; k < items.Length; k++)
		{
			p[k] = arena.Hold(items[k], take);
		}
		return p;
	}

	/// The items of a block Rust returned, copied out whole.
	public static T[] Block<T>(void* ptr, nuint len) where T : unmanaged
	{
		var n = checked((int)len);
		if (n == 0)
		{
			return System.Array.Empty<T>();
		}
		var items = new T[n];
		new ReadOnlySpan<T>(ptr, n).CopyTo(items);
		return items;
	}

	/// The `GCHandle` Rust holds as a callback's data, freed once Rust lets it go.
	public static void* Give(object target) => (void*)GCHandle.ToIntPtr(GCHandle.Alloc(target));

	/// The object behind data `Give` made.
	public static T Held<T>(void* data) where T : class => (T)GCHandle.FromIntPtr((IntPtr)data).Target!;

	/// Frees data `Give` made.
	public static void Release(void* data) => GCHandle.FromIntPtr((IntPtr)data).Free();

	/// Wakes a waker Rust returned.
	public static void Wake(CWaker w)
	{
		if (w.wake != IntPtr.Zero)
		{
			((delegate* unmanaged[Cdecl]<void*, void>)w.wake)(w.data);
		}
	}

	/// Drops a waker Rust returned.
	public static void Drop(CWaker w)
	{
		if (w.drop != IntPtr.Zero)
		{
			((delegate* unmanaged[Cdecl]<void*, void>)w.drop)(w.data);
		}
	}

	/// The C waker of `wake`, a C# action, which Rust calls from any thread until it drops it.
	public static CWaker Waker(Action wake) =>
		new CWaker { wake = Callbacks.ActionWake, drop = Callbacks.ActionDrop, data = Give(wake) };

	/// The C future of `run`, which Rust polls from any thread until it drops it.
	public static CForeignFuture Future(Func<CancellationToken, Task> run) =>
		new CForeignFuture { poll = Callbacks.FuturePoll, free = Callbacks.FutureFree, data = Give(new ForeignFuture(run)) };

	/// The C future of a value of `run`, whose ready poll hands the task it ended with to `set`,
	/// with the slot that poll was lent, which sets its output there, or its error for a
	/// `Result`. What `set` throws aborts, as nothing awaits the poll to throw to.
	public static CValueFuture ValueFuture(Func<CancellationToken, Task> run, Action<IntPtr, Task> set) =>
		new CValueFuture { poll = Callbacks.SlotPoll, free = Callbacks.FutureFree, data = Give(new ForeignFuture(run, set)) };

	/// The output of `task`, a future of a value's, or the exception it ended with, thrown again.
	public static T Settled<T>(Task task)
	{
		if (task is Task<T> typed)
		{
			return typed.GetAwaiter().GetResult();
		}
		// `Run`'s proxy, which holds what the function threw before returning a task.
		task.GetAwaiter().GetResult();
		Abort("a future of a value C# implements returned a task of another output");
		return default!;
	}

	/// What tells a payload C# produced from any other before its data is read: an address
	/// unique to this runtime, as another binding in the process has its own. Every export's
	/// C# shares it, since this runtime reads each one's payload the same way.
	public static readonly void* PayloadTag = (void*)Marshal.AllocHGlobal(1);

	/// The C payload future of `run`, whose finished task, holding its output or exception,
	/// is the payload Rust hands back to `Payload` or only drops.
	public static CPayloadFuture PayloadFuture(Func<CancellationToken, Task> run) =>
		new CPayloadFuture { poll = Callbacks.PayloadPoll, free = Callbacks.FutureFree, data = Give(new ForeignFuture(run)) };

	/// The task a payload Rust handed back holds, the payload now the caller's: the one the
	/// input's function returned, or `Run`'s, which holds what it threw before returning one.
	static Task TakeTask(CPayload payload)
	{
		if (payload.tag != PayloadTag || payload.data == null)
		{
			Abort("a payload Rust handed back is not one C# produced");
		}
		var task = Held<Task>(payload.data);
		Release(payload.data);
		return task;
	}

	/// The output of the task a payload Rust handed back holds as `READY`, or its exception
	/// as `ERROR`. A task of another output aborts.
	public static int TakePayload<T>(CPayload payload, out T value, out Exception? error)
	{
		var task = TakeTask(payload);
		value = default!;
		error = null;
		if (task is Task<T> typed && typed.Status == TaskStatus.RanToCompletion)
		{
			value = typed.Result;
			return PollReady;
		}
		if (task.Status != TaskStatus.RanToCompletion)
		{
			try
			{
				task.GetAwaiter().GetResult();
			}
			catch (Exception e)
			{
				error = e;
				return PollError;
			}
		}
		Abort("a payload Rust handed back holds a task of another output");
		return PollError;
	}

	/// The output of the task a payload holds, or its exception rethrown, as a call generic
	/// over its input tasks' output returns it: the input's own task where it is one of `T`
	/// that succeeded or was cancelled, so a cancellation keeps its exception and token. A
	/// faulted one is rethrown, as where the call pended, which reports a fault with an
	/// `OperationCanceledException` as a cancellation too.
	public static ValueTask<T> Payload<T>(CPayload payload)
	{
		var task = TakeTask(payload);
		if (task is Task<T> typed && !typed.IsFaulted)
		{
			return new ValueTask<T>(typed);
		}
		if (task.Status == TaskStatus.RanToCompletion)
		{
			Abort("a payload Rust handed back holds a task of another output");
		}
		return new ValueTask<T>(Rethrown<T>(task));
	}

	/// The C reader of `reader`, lent for one call, whose data the caller releases after it.
	public static CForeignReader Reader(ISeekableReader reader) =>
		new CForeignReader
		{
			read = Callbacks.ReaderRead,
			seek = Callbacks.ReaderSeek,
			data = Give(reader ?? throw new ArgumentNullException(nameof(reader))),
		};

	/// FNV-1a of `bytes`: what `Str`, `PathBuf`, `Bytes`, and a binding's byte arrays hash by.
	public static int HashBytes(ReadOnlySpan<byte> bytes)
	{
		unchecked
		{
			var h = (int)2166136261;
			foreach (var b in bytes)
			{
				h = (h ^ b) * 16777619;
			}
			return h;
		}
	}

	/// The handle of `o`, held for a call until `Exit` takes `slot`; throws once it is closed.
	[MethodImpl(MethodImplOptions.AggressiveInlining)]
	public static IntPtr Enter(RustObject o, out int slot) => o.enter(out slot);

	/// The handle of `o`, or null for none, held as `Enter` holds it.
	public static IntPtr EnterOption(RustObject? o, out int slot)
	{
		if (o == null)
		{
			slot = -1;
			return IntPtr.Zero;
		}
		return o.enter(out slot);
	}

	/// Ends a call's hold of `o`, which `Enter` gave `slot`, if it holds one.
	[MethodImpl(MethodImplOptions.AggressiveInlining)]
	public static void Exit(RustObject? o, int slot) => o?.exit(slot);

	/// Closes `o`, if any, whose value a call moved out.
	public static void Moved(RustObject? o) => o?.moved();

	/// Ends `o`, a handle Rust lent for the call that returns now.
	public static void End(RustObject o) => o.end();

	/// What a call lowers its arguments into that must outlive the C values but not the call:
	/// pins of C#'s memory, arrays it allocates, and holds of the objects it borrows.
	public sealed unsafe class Arena : IDisposable
	{
		List<MemoryHandle>? pins;
		List<IntPtr>? allocs;
		List<(RustObject, int, bool)>? holds;
		List<GCHandle>? handles;

		internal void Add(MemoryHandle pin) => (pins ??= new List<MemoryHandle>()).Add(pin);

		internal void Add(void* alloc) => (allocs ??= new List<IntPtr>()).Add((IntPtr)alloc);

		internal void Add(GCHandle handle) => (handles ??= new List<GCHandle>()).Add(handle);

		/// The handle of `o`, held until the call returns; `take` closes it then, as Rust took its value.
		public IntPtr Hold(RustObject o, bool take)
		{
			var raw = o.enter(out var slot);
			(holds ??= new List<(RustObject, int, bool)>()).Add((o, slot, take));
			return raw;
		}

		/// A pinned pointer to `bytes`, or the empty one, for a view.
		public Buf View(ReadOnlyMemory<byte> bytes) => Ffi.View(bytes, this);

		public Buf View(Bytes bytes) => bytes.View(this);

		public Buf View(Str text) => Ffi.View(text.Utf8, this);

		public Buf View(PathBuf path) => Ffi.View(path.Bytes, this);

		/// Whether the objects held next move into the call, as a value Rust takes does.
		public bool Take = true;

		/// Whether the call ran, so each object it took moved out.
		public bool Ran;

		public void Dispose()
		{
			if (pins != null)
			{
				foreach (var pin in pins)
				{
					pin.Dispose();
				}
			}
			if (allocs != null)
			{
				foreach (var p in allocs)
				{
					Marshal.FreeHGlobal(p);
				}
			}
			if (handles != null)
			{
				foreach (var h in handles)
				{
					h.Free();
				}
			}
			if (holds != null)
			{
				foreach (var (o, slot, take) in holds)
				{
					o.exit(slot);
					if (take && Ran)
					{
						o.moved();
					}
				}
			}
		}
	}
}

/// An object Rust owns behind a handle, which it frees once disposed and no call holds it,
/// or once the garbage collector finds it unreachable. Each call holds the handle, so a
/// dispose frees it only once no call does, and a call after it throws
/// `ObjectDisposedException`. Dispose of one whose value Rust checks drops the value as
/// Rust's own drop does, throwing while a call borrows it in Rust; of any other, it throws
/// while a call holds it.
public abstract unsafe class RustObject : IDisposable
{
	/// The handle, an `Arc` Rust made.
	internal readonly IntPtr raw;

	/// The holds, one for the owner until closed and one per call, shifted past a bit set
	/// once closed, one set while a dispose that may yet fail decides, and one set once calls
	/// contended for them, after which they hold it in `slots`: one word, so a call reads them
	/// all at once, and below `Held` only once no hold is left.
	long state = Held;

	/// What a slot holds for this handle, given once calls first contend for it, before
	/// `Bias`: unique while the handle lives, unlike `raw`, which Rust reuses once freed.
	long key;

	/// Whether Rust lent the handle for one call, so C# never frees it.
	readonly bool lent;

	const long Closed = 1, Bias = 2, Closing = 4, Held = 8;

	/// Set in a slot whose hold a close counted.
	const long Revoked = 1;

	// Once calls contend for a handle's count, each holds it in a slot of `slots` instead, so
	// threads sharing a handle write nothing in common. A close that would free the handle
	// claims it closed first, then counts each hold it finds there, which lets go through the
	// count, so the last to let go frees it: ffi/tests/hold.rs models this. A cache line of
	// rows to a column, which the thread picks, and a row per handle: two threads in one
	// column, or two handles in one row on one thread, use the count. Two cache lines to a
	// column, of which it uses one's worth, so a column shares no line with the next
	// wherever the array starts.
	const int RowBits = 3, ColumnBits = 8, Stride = 2 << RowBits;
	static readonly long[] slots = new long[Stride << ColumnBits];

	/// The last key given, in steps of two, so a key's low bit is clear for `Revoked`.
	static long keys;

	protected RustObject(IntPtr raw, bool lent = false)
	{
		this.raw = raw;
		this.lent = lent;
		if (lent)
		{
			GC.SuppressFinalize(this);
		}
	}

	/// Frees the handle.
	protected abstract void free(IntPtr raw);

	/// Whether Rust checks its value, which `drop` then drops.
	protected virtual bool dropped => false;

	/// Drops the value now, as Rust's `drop` would, writing why it could not to `status`;
	/// given `commit`, Rust calls it with `state` once the drop can no longer fail.
	protected virtual void drop(IntPtr raw, int* status, IntPtr commit, long* state)
	{
	}

	/// Runs what other threads left the closing handle `raw` in its library, or, given none,
	/// what they left this thread: whether any ran. Only a class whose value Rust checks drains.
	protected virtual bool drain(IntPtr raw) => false;

	/// The error a refused drop throws, which wrote `status`, as its library words it.
	protected virtual Exception failure(int status, string what) =>
		new InvalidOperationException(what + ": status " + status);

	/// The handle, held for a call until `exit` takes `slot`; throws once closed.
	[MethodImpl(MethodImplOptions.AggressiveInlining)]
	internal IntPtr enter(out int slot)
	{
		var n = Volatile.Read(ref state);
		if ((n & (Closed | Bias)) == 0 && Interlocked.CompareExchange(ref state, n + Held, n) == n)
		{
			slot = -1;
			return raw;
		}
		slot = contend();
		return raw;
	}

	/// `enter` once calls contend for it: in the table, unless another handle or thread has
	/// its slot, then in the count, after which later calls go to the table.
	int contend()
	{
		if ((Volatile.Read(ref state) & Bias) != 0)
		{
			var i = slot();
			var k = Volatile.Read(ref key);
			if (Interlocked.CompareExchange(ref slots[i], k, 0) == 0)
			{
				if ((Volatile.Read(ref state) & Closed) == 0)
				{
					return i;
				}
				// A close claimed it meanwhile, and may have counted this hold.
				if (Interlocked.CompareExchange(ref slots[i], 0, k) != k)
				{
					Volatile.Write(ref slots[i], 0);
					exit(-1);
				}
				throw new ObjectDisposedException(GetType().Name);
			}
		}
		while (true)
		{
			var n = Volatile.Read(ref state);
			if ((n & Closed) != 0)
			{
				throw new ObjectDisposedException(GetType().Name);
			}
			if (Interlocked.CompareExchange(ref state, n + Held, n) == n)
			{
				break;
			}
		}
		if (Volatile.Read(ref key) == 0)
		{
			Interlocked.CompareExchange(ref key, Interlocked.Add(ref keys, 2), 0);
		}
		while (true)
		{
			var n = Volatile.Read(ref state);
			if ((n & Bias) != 0 || Interlocked.CompareExchange(ref state, n | Bias, n) == n)
			{
				return -1;
			}
		}
	}

	/// This thread's slot of the table for this handle: a column of a cache line per thread,
	/// and a row in it per handle.
	int slot()
	{
		var column = unchecked((int)((uint)Environment.CurrentManagedThreadId * 0x9E3779B9u >> (32 - ColumnBits)));
		var row = unchecked((int)(((ulong)raw >> 4) * 0x9E3779B97F4A7C15UL >> (64 - RowBits)));
		return column * Stride + row;
	}

	/// Ends a call's hold, wherever `enter` put it, freeing the handle if it closed meanwhile
	/// and this was the last.
	[MethodImpl(MethodImplOptions.AggressiveInlining)]
	internal void exit(int slot)
	{
		if (slot >= 0 && Interlocked.Exchange(ref slots[slot], 0) == Volatile.Read(ref key))
		{
			return;
		}
		freed(Interlocked.Add(ref state, -Held));
	}

	/// Frees it once no hold is left, which happens once.
	void freed(long n)
	{
		if (n < Held && !lent)
		{
			free(raw);
		}
	}

	/// Whether a call holds it in the table.
	bool listed()
	{
		if ((Volatile.Read(ref state) & Bias) == 0)
		{
			return false;
		}
		var k = Volatile.Read(ref key);
		for (var i = slot() % Stride; i < slots.Length; i += Stride)
		{
			if (Volatile.Read(ref slots[i]) == k)
			{
				return true;
			}
		}
		return false;
	}

	/// Closes it once a call moved its value out, freeing the handle once no call holds it.
	internal void moved() => abandon();

	/// Ends a lent handle once the call Rust lent it for returns, which Rust frees next: a call
	/// still holding it would reach the freed handle, so it aborts.
	internal void end()
	{
		abandon();
		if ((Volatile.Read(ref state) & ~Bias) != Closed)
		{
			Ffi.Abort(GetType().Name + ": a call still holds it when its lend ends", null);
		}
	}

	/// Whether it is closed.
	public bool IsClosed => (Volatile.Read(ref state) & Closed) != 0;

	/// Gives up the owner's hold, freeing it once no call holds one.
	void abandon()
	{
		while (true)
		{
			var n = Volatile.Read(ref state);
			// A close is deciding: wait for its outcome, which may leave it open.
			if ((n & Closing) != 0)
			{
				Thread.Yield();
				continue;
			}
			if ((n & Closed) != 0)
			{
				return;
			}
			if (Interlocked.CompareExchange(ref state, n | Closed, n) == n)
			{
				break;
			}
		}
		GC.SuppressFinalize(this);
		// Claimed closed, so each call holding it in the table did so before: count them.
		if ((Volatile.Read(ref state) & Bias) != 0)
		{
			var k = Volatile.Read(ref key);
			for (var i = slot() % Stride; i < slots.Length; i += Stride)
			{
				if (Volatile.Read(ref slots[i]) == k)
				{
					Interlocked.Add(ref state, Held);
					if (Interlocked.CompareExchange(ref slots[i], k | Revoked, k) != k)
					{
						Interlocked.Add(ref state, -Held);
					}
				}
			}
		}
		exit(-1);
	}

	/// Drops its value through Rust's own `drop`, then frees its handle once no call holds
	/// it. A value a call borrows is refused, as Rust refuses that drop, throwing and leaving
	/// it open; a second dispose does nothing.
	public void Dispose()
	{
		if (lent)
		{
			abandon();
			return;
		}
		if (dropped)
		{
			disposeChecked();
			return;
		}
		while (true)
		{
			var n = Volatile.Read(ref state);
			// Another dispose is deciding: wait for its outcome, which may leave it open.
			if ((n & Closing) != 0)
			{
				Thread.Yield();
				continue;
			}
			if ((n & Closed) != 0)
			{
				return;
			}
			if ((n & ~Bias) != Held)
			{
				throw Borrowed();
			}
			if (Interlocked.CompareExchange(ref state, n | Closed | Closing, n) == n)
			{
				break;
			}
		}
		// Claimed closed, so a call holding it in the table after this finds it closed, and
		// one before is in the table. A call that left the table finding it closed held
		// nothing, so the count is still the owner's alone.
		if (listed())
		{
			Interlocked.Add(ref state, -(Closed | Closing));
			throw Borrowed();
		}
		Volatile.Write(ref state, Closed);
		GC.SuppressFinalize(this);
		freed(Closed);
	}

	Exception Borrowed() => new InvalidOperationException(GetType().Name + ".Dispose: a handle is already borrowed");

	/// `Dispose` of a handle whose value Rust checks.
	void disposeChecked()
	{
		while (true)
		{
			// Held by no call, as soon after its return: claimed closed so none starts, then
			// the value dropped and the handle freed in one crossing. A call meanwhile throws
			// as closed, as one racing any dispose may. A drop that passed stored `Closed`
			// itself.
			while (Interlocked.CompareExchange(ref state, Closed | Closing, Held) != Held)
			{
				if (disposeMet())
				{
					return;
				}
			}
			int status = 0;
			fixed (long* s = &state)
			{
				drop(raw, &status, Callbacks.Commit, s);
			}
			if (status == 0)
			{
				GC.SuppressFinalize(this);
				free(raw);
				return;
			}
			// Rust refused the drop, before it committed: reopened. It refused before
			// draining what other threads left this one, which may end the borrow that
			// refused it: drained, it tries again.
			Volatile.Write(ref state, Held);
			if (drain(raw))
			{
				continue;
			}
			throw failure(status, GetType().Name + ".Dispose");
		}
	}

	/// `disposeChecked` once a call holds it or another dispose is deciding: whether it is
	/// done, rather than to try the one crossing again.
	bool disposeMet()
	{
		var n = Volatile.Read(ref state);
		// Another dispose is deciding: wait for its outcome, which may leave it open. Rust
		// clears `Closing` once the drop can no longer fail, and runs none of the program's
		// code on the deciding thread before then, so a dispose a `Drop` makes, from any
		// thread, finds it closed rather than waiting on itself.
		if ((n & Closing) != 0)
		{
			drain(IntPtr.Zero);
			Thread.Yield();
			return false;
		}
		if ((n & Closed) != 0)
		{
			return true;
		}
		int slot;
		IntPtr r;
		try
		{
			r = enter(out slot);
		}
		catch (ObjectDisposedException)
		{
			return false;
		}
		int status = 0;
		try
		{
			drop(r, &status, IntPtr.Zero, null);
		}
		finally
		{
			exit(slot);
		}
		if (status != 0)
		{
			throw failure(status, GetType().Name + ".Dispose");
		}
		abandon();
		return true;
	}

	~RustObject()
	{
		if ((Volatile.Read(ref state) & Closed) == 0)
		{
			free(raw);
		}
	}
}

/// Rust's text: UTF-8, which C#'s `string` converts to only where it holds no lone
/// surrogate, as Rust's text never does. `Str.From` and the implicit conversion check a
/// `string` once; `ToString()` gives one back.
public readonly struct Str : IEquatable<Str>, IComparable<Str>
{
	static readonly System.Text.UTF8Encoding strict = new System.Text.UTF8Encoding(false, true);

	/// Its UTF-8 bytes.
	public ReadOnlyMemory<byte> Utf8 { get; }

	internal Str(ReadOnlyMemory<byte> utf8)
	{
		Utf8 = utf8;
	}

	/// `text` as Rust's, throwing an `ArgumentException` where it holds a lone surrogate,
	/// which no Rust text holds.
	public static Str From(string text)
	{
		if (text == null)
		{
			throw new ArgumentNullException(nameof(text));
		}
		try
		{
			return new Str(strict.GetBytes(text));
		}
		catch (System.Text.EncoderFallbackException e)
		{
			throw new ArgumentException("a string holding a lone surrogate is no Rust text", nameof(text), e);
		}
	}

	/// The text of `utf8`, copied, so a later change to the caller's bytes cannot unmake it,
	/// throwing an `ArgumentException` unless it is UTF-8.
	public static Str FromUtf8(ReadOnlySpan<byte> utf8)
	{
		var copy = utf8.ToArray();
		try
		{
			strict.GetCharCount(copy);
		}
		catch (System.Text.DecoderFallbackException e)
		{
			throw new ArgumentException("bytes that are not UTF-8 are no Rust text", nameof(utf8), e);
		}
		return new Str(copy);
	}

	public static implicit operator Str(string text) => From(text);

	/// Its length in bytes, as Rust's `len`.
	public int Length => Utf8.Length;

	public override string ToString() => System.Text.Encoding.UTF8.GetString(Utf8.Span);

	public bool Equals(Str other) => Utf8.Span.SequenceEqual(other.Utf8.Span);

	public override bool Equals(object? obj) => obj is Str other && Equals(other);

	public override int GetHashCode() => Ffi.HashBytes(Utf8.Span);

	/// Rust's order of text: by its bytes.
	public int CompareTo(Str other) => Utf8.Span.SequenceCompareTo(other.Utf8.Span);

	public static bool operator ==(Str a, Str b) => a.Equals(b);

	public static bool operator !=(Str a, Str b) => !a.Equals(b);
}

/// A Rust path: the OS's bytes, any on Unix and WTF-8 on Windows, so one that is no text
/// keeps them.
public readonly struct PathBuf : IEquatable<PathBuf>
{
	/// Its bytes as the OS holds them.
	public ReadOnlyMemory<byte> Bytes { get; }

	/// The path of `bytes`, copied, so a later change to the caller's bytes cannot unmake it:
	/// on Windows, throwing an `ArgumentException` unless they are WTF-8.
	public PathBuf(ReadOnlySpan<byte> bytes)
	{
		var copy = bytes.ToArray();
		if (Ffi.Windows && !Ffi.IsWtf8(copy))
		{
			throw new ArgumentException("bytes that are not WTF-8 are no Windows path", nameof(bytes));
		}
		Bytes = copy;
	}

	/// Rust's bytes of a path, as they are.
	internal PathBuf(byte[] bytes, bool unchecked_)
	{
		Bytes = bytes;
	}

	/// The path of `text`, throwing an `ArgumentException` where it holds a lone surrogate.
	public PathBuf(string text)
	{
		Bytes = Str.From(text).Utf8;
	}

	public static implicit operator PathBuf(string text) => new PathBuf(text);

	/// Its text, throwing a `FormatException` unless it is UTF-8.
	public string ToText()
	{
		try
		{
			return new System.Text.UTF8Encoding(false, true).GetString(Bytes.Span);
		}
		catch (System.Text.DecoderFallbackException e)
		{
			throw new FormatException("the path is not UTF-8", e);
		}
	}

	/// Its text, each part that is not UTF-8 as U+FFFD, as Rust's `display` shows it.
	public override string ToString() => System.Text.Encoding.UTF8.GetString(Bytes.Span);

	public bool Equals(PathBuf other) => Bytes.Span.SequenceEqual(other.Bytes.Span);

	public override bool Equals(object? obj) => obj is PathBuf other && Equals(other);

	public override int GetHashCode() => Ffi.HashBytes(Bytes.Span);
}

/// Rust's bytes, a `Vec&lt;u8&gt;`, `&amp;[u8]`, or `bytes::Bytes`. Those a call returns lend Rust's
/// buffer with no copy, past `Copied` of them, until `Dispose()`, as `using` calls, frees it
/// once no call reads it; a read after throws `ObjectDisposedException`. The collector frees
/// one never disposed only if no `Span` or `Memory` of it was ever taken, since a view lives
/// on where its owner looks unreachable: so dispose one that was viewed, and read no view
/// taken before its dispose after it. C#'s own, `byte[]` or `ReadOnlyMemory&lt;byte&gt;`, convert
/// with no copy, and `default` is empty. No conversion takes a view: `Span` does, in sight.
public readonly struct Bytes : IDisposable, IEquatable<Bytes>
{
	/// Up to this many bytes a call returns are copied into C#'s memory, which costs less
	/// than a lend, a finalizable object: 77 ns to read one of any size, against a copy's
	/// 66 at 256 bytes and 111 at 1 KiB.
	internal const int Copied = 512;

	/// Its memory: C#'s, or a lend of Rust's buffer.
	public ReadOnlyMemory<byte> Memory { get; }

	/// The bytes `memory` holds, with no copy: the caller's to leave unchanged while Rust reads them.
	public Bytes(ReadOnlyMemory<byte> memory)
	{
		Memory = memory;
	}

	public static implicit operator Bytes(byte[] bytes) => new Bytes(bytes);

	public static implicit operator Bytes(ReadOnlyMemory<byte> memory) => new Bytes(memory);

	/// How many bytes it holds.
	public int Length => Memory.Length;

	/// A view of its bytes, valid until its dispose: so a call it is passed to as a span
	/// reads it only while the caller disposes it after the call.
	public ReadOnlySpan<byte> Span => Memory.Span;

	/// A copy of its bytes in a new array.
	public byte[] ToArray()
	{
		var lease = Enter(out var bytes);
		try
		{
			return bytes.ToArray();
		}
		finally
		{
			lease?.Exit();
		}
	}

	/// Frees Rust's buffer once no call reads it, if it lends one; any read after throws.
	public void Dispose()
	{
		if (MemoryMarshal.TryGetMemoryManager(Memory, out Lease? lease) && lease != null)
		{
			lease.Close();
		}
	}

	/// Whether it holds the same bytes as `other`.
	public bool Equals(Bytes other)
	{
		var a = Enter(out var x);
		try
		{
			var b = other.Enter(out var y);
			try
			{
				return x.SequenceEqual(y);
			}
			finally
			{
				b?.Exit();
			}
		}
		finally
		{
			a?.Exit();
		}
	}

	public override bool Equals(object? obj) => obj is Bytes other && Equals(other);

	public override int GetHashCode()
	{
		var lease = Enter(out var bytes);
		try
		{
			return Ffi.HashBytes(bytes);
		}
		finally
		{
			lease?.Exit();
		}
	}

	public static bool operator ==(Bytes a, Bytes b) => a.Equals(b);

	public static bool operator !=(Bytes a, Bytes b) => !a.Equals(b);

	/// Its bytes, read with no view taken, and the lease to exit after, if it lends Rust's.
	internal unsafe Lease? Enter(out ReadOnlySpan<byte> bytes)
	{
		// .NET Standard 2.1 marks no `lease` non-null on success, so test it.
		if (!MemoryMarshal.TryGetMemoryManager(Memory, out Lease? lease, out var start, out var length) || lease == null)
		{
			bytes = Memory.Span;
			return null;
		}
		lease.Enter();
		bytes = lease.Read(start, length);
		return lease;
	}

	/// A view of it for a call, which `arena` holds until the call returns.
	internal unsafe Buf View(Arena arena)
	{
		if (!MemoryMarshal.TryGetMemoryManager(Memory, out Lease? lease, out var start, out var length) || lease == null)
		{
			return Ffi.View(Memory, arena);
		}
		lease.Enter();
		arena.Add(new MemoryHandle(lease.Pointer(start), default, lease));
		return new Buf { ptr = length == 0 ? Ffi.Empty : lease.Pointer(start), len = (nuint)length, owner = null };
	}

}

public static unsafe partial class Ffi
{
	/// A buffer Rust returned, which `Bytes` lends: freed once closed and no call reads it, or
	/// by the collector if no view of it was ever taken.
	internal sealed unsafe class Lease : MemoryManager<byte>
	{
		const int Closed = 1;
		const int Hold = 2;

		readonly Buf buf;

		/// The calls reading it, times `Hold`, and whether it is closed.
		int state;

		/// Whether a view was taken, which may outlive what the collector sees reaching it.
		volatile bool viewed;

		internal Lease(Buf buf)
		{
			this.buf = buf;
		}

		/// Its bytes from `start`, `length` of them, for a caller that holds it.
		internal ReadOnlySpan<byte> Read(int start, int length) => new ReadOnlySpan<byte>(buf.ptr + start, length);

		internal byte* Pointer(int start) => buf.ptr + start;

		/// Holds it for a read, throwing once it is closed.
		internal void Enter()
		{
			while (true)
			{
				var s = Volatile.Read(ref state);
				if ((s & Closed) != 0)
				{
					throw new ObjectDisposedException(nameof(Bytes));
				}
				if (Interlocked.CompareExchange(ref state, s + Hold, s) == s)
				{
					return;
				}
			}
		}

		/// Ends a read, freeing the buffer if it was the last of a closed one.
		internal void Exit()
		{
			if (Interlocked.Add(ref state, -Hold) == Closed)
			{
				Free();
			}
		}

		/// Closes it, freeing the buffer once no read holds it.
		internal void Close()
		{
			while (true)
			{
				var s = Volatile.Read(ref state);
				if ((s & Closed) != 0)
				{
					return;
				}
				if (Interlocked.CompareExchange(ref state, s | Closed, s) == s)
				{
					if (s == 0)
					{
						Free();
					}
					return;
				}
			}
		}

		void Free()
		{
			GC.SuppressFinalize(this);
			Ffi.Free(buf);
		}

		// The base's would call `GetSpan`, taking a view.
		public override Memory<byte> Memory => CreateMemory(checked((int)buf.len));

		public override Span<byte> GetSpan()
		{
			if ((Volatile.Read(ref state) & Closed) != 0)
			{
				throw new ObjectDisposedException(nameof(Bytes));
			}
			viewed = true;
			return new Span<byte>(buf.ptr, checked((int)buf.len));
		}

		/// Holds it until `Unpin`, as a call reading it in place does.
		public override MemoryHandle Pin(int index = 0)
		{
			if (unchecked((uint)index) > buf.len)
			{
				throw new ArgumentOutOfRangeException(nameof(index));
			}
			Enter();
			viewed = true;
			return new MemoryHandle(buf.ptr + index, default, this);
		}

		public override void Unpin() => Exit();

		// `Bytes.Dispose()` closes it; disposing it another way, as through `MemoryMarshal`, does too.
		protected override void Dispose(bool disposing) => Close();

		// CA2015 warns that a finalizer may free memory a `Span` still reads: this one frees only
		// a lease no view of was ever taken.
#pragma warning disable CA2015
		~Lease()
		{
			if (!viewed && (Volatile.Read(ref state) & Closed) == 0)
			{
				Ffi.Free(buf);
			}
		}
#pragma warning restore CA2015
	}
}

/// A Rust `char`: a Unicode scalar value, which C#'s `char` cannot hold past the BMP.
public readonly struct Scalar : IEquatable<Scalar>, IComparable<Scalar>
{
	/// Its code point.
	public uint Value { get; }

	/// The scalar `value`, throwing an `ArgumentOutOfRangeException` for a surrogate or past
	/// U+10FFFF.
	public Scalar(uint value)
	{
		if (value > 0x10FFFF || (value >= 0xD800 && value <= 0xDFFF))
		{
			throw new ArgumentOutOfRangeException(nameof(value), "not a Unicode scalar value");
		}
		Value = value;
	}

	internal Scalar(uint value, bool unchecked_)
	{
		Value = value;
	}

	public static implicit operator Scalar(char c) => new Scalar(c);

	public override string ToString() => char.ConvertFromUtf32((int)Value);

	public bool Equals(Scalar other) => Value == other.Value;

	public override bool Equals(object? obj) => obj is Scalar other && Equals(other);

	public override int GetHashCode() => (int)Value;

	public int CompareTo(Scalar other) => Value.CompareTo(other.Value);

	public static bool operator ==(Scalar a, Scalar b) => a.Value == b.Value;

	public static bool operator !=(Scalar a, Scalar b) => a.Value != b.Value;
}

/// A Rust `u128`, of its high and low 64 bits.
public readonly struct U128 : IEquatable<U128>, IComparable<U128>
{
	public ulong High { get; }
	public ulong Low { get; }

	public U128(ulong high, ulong low)
	{
		High = high;
		Low = low;
	}

	public static implicit operator U128(ulong v) => new U128(0, v);

	/// It as a `BigInteger`, which holds every value.
	public System.Numerics.BigInteger ToBigInteger() => (new System.Numerics.BigInteger(High) << 64) | Low;

	/// `v` as a `U128`, throwing an `ArgumentOutOfRangeException` unless it is in range.
	public static U128 From(System.Numerics.BigInteger v)
	{
		if (v.Sign < 0 || v >> 128 != 0)
		{
			throw new ArgumentOutOfRangeException(nameof(v), "not a u128");
		}
		return new U128((ulong)(v >> 64), (ulong)(v & ulong.MaxValue));
	}

#if NET
	public static implicit operator UInt128(U128 v) => new UInt128(v.High, v.Low);

	public static implicit operator U128(UInt128 v) => new U128((ulong)(v >> 64), unchecked((ulong)v));
#endif

	/// Its hex digits, zero-padded to `width`.
	public string ToHex(int width = 0)
	{
		var text = High == 0 ? Low.ToString("x") : High.ToString("x") + Low.ToString("x16");
		return text.PadLeft(width, '0');
	}

	public override string ToString() => ToBigInteger().ToString();

	public bool Equals(U128 other) => High == other.High && Low == other.Low;

	public override bool Equals(object? obj) => obj is U128 other && Equals(other);

	public override int GetHashCode() => (High ^ Low).GetHashCode();

	public int CompareTo(U128 other) => High != other.High ? High.CompareTo(other.High) : Low.CompareTo(other.Low);

	public static bool operator ==(U128 a, U128 b) => a.Equals(b);

	public static bool operator !=(U128 a, U128 b) => !a.Equals(b);
}

/// A Rust `i128`, of its two's complement high and low 64 bits.
public readonly struct I128 : IEquatable<I128>, IComparable<I128>
{
	public long High { get; }
	public ulong Low { get; }

	public I128(long high, ulong low)
	{
		High = high;
		Low = low;
	}

	public static implicit operator I128(long v) => new I128(v >> 63, unchecked((ulong)v));

	/// It as a `BigInteger`, which holds every value.
	public System.Numerics.BigInteger ToBigInteger() => (new System.Numerics.BigInteger(High) << 64) | Low;

	/// `v` as an `I128`, throwing an `ArgumentOutOfRangeException` unless it is in range.
	public static I128 From(System.Numerics.BigInteger v)
	{
		var high = v >> 64;
		if (high < long.MinValue || high > long.MaxValue)
		{
			throw new ArgumentOutOfRangeException(nameof(v), "not an i128");
		}
		return new I128((long)high, (ulong)(v & ulong.MaxValue));
	}

#if NET
	public static implicit operator Int128(I128 v) => new Int128(unchecked((ulong)v.High), v.Low);

	public static implicit operator I128(Int128 v) => new I128(unchecked((long)(v >> 64)), unchecked((ulong)v));
#endif

	public override string ToString() => ToBigInteger().ToString();

	public bool Equals(I128 other) => High == other.High && Low == other.Low;

	public override bool Equals(object? obj) => obj is I128 other && Equals(other);

	public override int GetHashCode() => (High ^ unchecked((long)Low)).GetHashCode();

	public int CompareTo(I128 other) => High != other.High ? High.CompareTo(other.High) : Low.CompareTo(other.Low);

	public static bool operator ==(I128 a, I128 b) => a.Equals(b);

	public static bool operator !=(I128 a, I128 b) => !a.Equals(b);
}

/// A Rust `Option&lt;T&gt;` inside another `Option`, whose one `null` cannot also say this one's
/// `None`: `Some(value)`, or `None`, which `default` is.
public readonly struct Option<T> : IEquatable<Option<T>>
{
	readonly T value;

	/// Whether it holds a value.
	public bool IsSome { get; }

	public bool IsNone => !IsSome;

	Option(T value)
	{
		this.value = value;
		IsSome = true;
	}

	public static Option<T> Some(T value) => new Option<T>(value);

	public static Option<T> None => default;

	/// Its value, throwing an `InvalidOperationException` for `None`.
	public T Value => IsSome ? value : throw new InvalidOperationException("None holds no value");

	public override string ToString() => IsSome ? "Some(" + value + ")" : "None";

	public bool Equals(Option<T> other) =>
		IsSome == other.IsSome && (!IsSome || EqualityComparer<T>.Default.Equals(value, other.value));

	public override bool Equals(object? obj) => obj is Option<T> other && Equals(other);

	public override int GetHashCode() => IsSome ? HashCode.Combine(1, value) : 0;

	public static bool operator ==(Option<T> a, Option<T> b) => a.Equals(b);

	public static bool operator !=(Option<T> a, Option<T> b) => !a.Equals(b);
}

/// A Rust `Result&lt;T, E&gt;` inside another value, or passed to a call: `Ok(value)` or
/// `Err(error)`. Its `default` is neither, which Rust cannot hold, so passing one throws
/// `InvalidOperationException`. A `()` side is a `ValueTuple`.
public readonly struct Result<T, E> : IEquatable<Result<T, E>>
{
	readonly T value;
	readonly E error;

	/// 1 for `Ok`, 2 for `Err`, and 0 for `default`, which is neither.
	readonly byte state;

	Result(byte state, T value, E error)
	{
		this.state = state;
		this.value = value;
		this.error = error;
	}

	public static Result<T, E> Ok(T value) => new Result<T, E>(1, value, default!);

	public static Result<T, E> Err(E error) => new Result<T, E>(2, default!, error);

	public bool IsOk => state == 1;

	public bool IsErr => state == 2;

	/// Its value, throwing an `InvalidOperationException` unless it is `Ok`.
	public T Value => state == 1 ? value : throw new InvalidOperationException("only an Ok holds a value");

	/// Its error, throwing an `InvalidOperationException` unless it is `Err`.
	public E Error => state == 2 ? error : throw new InvalidOperationException("only an Err holds an error");

	public override string ToString() => state switch
	{
		1 => "Ok(" + value + ")",
		2 => "Err(" + error + ")",
		_ => "default",
	};

	public bool Equals(Result<T, E> other) =>
		state == other.state
		&& (state != 1 || EqualityComparer<T>.Default.Equals(value, other.value))
		&& (state != 2 || EqualityComparer<E>.Default.Equals(error, other.error));

	public override bool Equals(object? obj) => obj is Result<T, E> other && Equals(other);

	public override int GetHashCode() => state switch
	{
		1 => HashCode.Combine(1, value),
		2 => HashCode.Combine(2, error),
		_ => 0,
	};

	public static bool operator ==(Result<T, E> a, Result<T, E> b) => a.Equals(b);

	public static bool operator !=(Result<T, E> a, Result<T, E> b) => !a.Equals(b);
}

/// A Rust `Duration`: whole seconds and the nanoseconds past them, below a second, so it
/// holds every value Rust's does and no other, which `TimeSpan` cannot.
public readonly struct Duration : IEquatable<Duration>, IComparable<Duration>
{
	public ulong Secs { get; }
	public uint Nanos { get; }

	/// `secs` and `nanos`, throwing an `ArgumentOutOfRangeException` for a second's
	/// nanoseconds or more.
	public Duration(ulong secs, uint nanos = 0)
	{
		if (nanos >= 1_000_000_000)
		{
			throw new ArgumentOutOfRangeException(nameof(nanos), "a second or more of nanoseconds");
		}
		Secs = secs;
		Nanos = nanos;
	}

	/// `span`, throwing an `ArgumentOutOfRangeException` for a negative one.
	public static Duration From(TimeSpan span)
	{
		if (span.Ticks < 0)
		{
			throw new ArgumentOutOfRangeException(nameof(span), "a negative duration");
		}
		return new Duration((ulong)(span.Ticks / TimeSpan.TicksPerSecond), (uint)(span.Ticks % TimeSpan.TicksPerSecond * 100));
	}

	/// It as a `TimeSpan`, throwing an `OverflowException` past its longest, and dropping
	/// what is below its 100 ns tick.
	public TimeSpan ToTimeSpan() => new TimeSpan(checked((long)Secs * TimeSpan.TicksPerSecond + Nanos / 100));

	public bool Equals(Duration other) => Secs == other.Secs && Nanos == other.Nanos;

	public override bool Equals(object? obj) => obj is Duration other && Equals(other);

	public override int GetHashCode() => (Secs, Nanos).GetHashCode();

	public int CompareTo(Duration other) => Secs != other.Secs ? Secs.CompareTo(other.Secs) : Nanos.CompareTo(other.Nanos);

	public override string ToString() => Secs + "s " + Nanos + "ns";

	public static bool operator ==(Duration a, Duration b) => a.Equals(b);

	public static bool operator !=(Duration a, Duration b) => !a.Equals(b);
}

/// An IPv4 address, as Rust's `Ipv4Addr` holds it.
public readonly struct Ipv4Addr : IEquatable<Ipv4Addr>
{
	/// Its 32 bits, the first octet highest, as Rust's `to_bits` gives them.
	public uint Bits { get; }

	public Ipv4Addr(uint bits)
	{
		Bits = bits;
	}

	public Ipv4Addr(byte a, byte b, byte c, byte d)
	{
		Bits = (uint)a << 24 | (uint)b << 16 | (uint)c << 8 | d;
	}

	/// Its 4 octets, in network order.
	public byte[] Octets() => unchecked(new[] { (byte)(Bits >> 24), (byte)(Bits >> 16), (byte)(Bits >> 8), (byte)Bits });

	/// It as an `IPAddress`.
	public System.Net.IPAddress ToIPAddress() => new System.Net.IPAddress(Octets());

	/// `address`, throwing an `ArgumentException` unless it is IPv4.
	public static Ipv4Addr From(System.Net.IPAddress address)
	{
		if (address.AddressFamily != System.Net.Sockets.AddressFamily.InterNetwork)
		{
			throw new ArgumentException("not an IPv4 address", nameof(address));
		}
		var o = address.GetAddressBytes();
		return new Ipv4Addr(o[0], o[1], o[2], o[3]);
	}

	public override string ToString() => $"{Bits >> 24}.{(Bits >> 16) & 255}.{(Bits >> 8) & 255}.{Bits & 255}";

	public bool Equals(Ipv4Addr other) => Bits == other.Bits;

	public override bool Equals(object? obj) => obj is Ipv4Addr other && Equals(other);

	public override int GetHashCode() => unchecked((int)Bits);
}

/// An IPv6 address, as Rust's `Ipv6Addr` holds it.
public readonly struct Ipv6Addr : IEquatable<Ipv6Addr>
{
	readonly ulong high, low;

	/// The address of `octets`, in network order, throwing an `ArgumentException` unless it
	/// holds exactly 16.
	public Ipv6Addr(ReadOnlySpan<byte> octets)
	{
		if (octets.Length != 16)
		{
			throw new ArgumentException("an IPv6 address is 16 octets", nameof(octets));
		}
		high = 0;
		low = 0;
		for (var k = 0; k < 8; k++)
		{
			high = high << 8 | octets[k];
			low = low << 8 | octets[k + 8];
		}
	}

	/// Its `k`th octet.
	public byte this[int k] => unchecked((byte)((k < 8 ? high : low) >> (56 - 8 * (k % 8))));

	/// Its 16 octets, in network order.
	public byte[] Octets()
	{
		var octets = new byte[16];
		for (var k = 0; k < 16; k++)
		{
			octets[k] = this[k];
		}
		return octets;
	}

	/// It as an `IPAddress`, with no scope, which Rust's has none of.
	public System.Net.IPAddress ToIPAddress() => new System.Net.IPAddress(Octets());

	/// `address`, throwing an `ArgumentException` unless it is IPv6 with no scope.
	public static Ipv6Addr From(System.Net.IPAddress address)
	{
		if (address.AddressFamily != System.Net.Sockets.AddressFamily.InterNetworkV6 || address.ScopeId != 0)
		{
			throw new ArgumentException("not an IPv6 address without a scope", nameof(address));
		}
		return new Ipv6Addr(address.GetAddressBytes());
	}

	public override string ToString() => ToIPAddress().ToString();

	public bool Equals(Ipv6Addr other) => high == other.high && low == other.low;

	public override bool Equals(object? obj) => obj is Ipv6Addr other && Equals(other);

	public override int GetHashCode() => (high, low).GetHashCode();
}

/// An IP address of either family, as Rust's `IpAddr`: exactly one of `V4` and `V6`.
public readonly struct IpAddr : IEquatable<IpAddr>
{
	// One family at a time, so `default` is 0.0.0.0, as Rust holds no address of neither.
	readonly Ipv4Addr v4;
	readonly Ipv6Addr v6;
	readonly bool isV6;

	public Ipv4Addr? V4 => isV6 ? null : v4;
	public Ipv6Addr? V6 => isV6 ? v6 : null;

	public IpAddr(Ipv4Addr v4)
	{
		this.v4 = v4;
		v6 = default;
		isV6 = false;
	}

	public IpAddr(Ipv6Addr v6)
	{
		v4 = default;
		this.v6 = v6;
		isV6 = true;
	}

	public static implicit operator IpAddr(Ipv4Addr v4) => new IpAddr(v4);

	public static implicit operator IpAddr(Ipv6Addr v6) => new IpAddr(v6);

	public override string ToString() => V6 is Ipv6Addr v6 ? v6.ToString() : V4!.Value.ToString();

	public bool Equals(IpAddr other) => V4.Equals(other.V4) && V6.Equals(other.V6);

	public override bool Equals(object? obj) => obj is IpAddr other && Equals(other);

	public override int GetHashCode() => (V4, V6).GetHashCode();
}

/// An IPv4 socket address, as Rust's `SocketAddrV4`.
public readonly struct SocketAddrV4 : IEquatable<SocketAddrV4>
{
	public Ipv4Addr Ip { get; }
	public ushort Port { get; }

	public SocketAddrV4(Ipv4Addr ip, ushort port)
	{
		Ip = ip;
		Port = port;
	}

	public override string ToString() => $"{Ip}:{Port}";

	public bool Equals(SocketAddrV4 other) => Ip.Equals(other.Ip) && Port == other.Port;

	public override bool Equals(object? obj) => obj is SocketAddrV4 other && Equals(other);

	public override int GetHashCode() => (Ip, Port).GetHashCode();
}

/// An IPv6 socket address, as Rust's `SocketAddrV6`, with its flow label and scope.
public readonly struct SocketAddrV6 : IEquatable<SocketAddrV6>
{
	public Ipv6Addr Ip { get; }
	public ushort Port { get; }
	public uint FlowInfo { get; }
	public uint ScopeId { get; }

	public SocketAddrV6(Ipv6Addr ip, ushort port, uint flowInfo = 0, uint scopeId = 0)
	{
		Ip = ip;
		Port = port;
		FlowInfo = flowInfo;
		ScopeId = scopeId;
	}

	public override string ToString() => ScopeId == 0 ? $"[{Ip}]:{Port}" : $"[{Ip}%{ScopeId}]:{Port}";

	public bool Equals(SocketAddrV6 other) =>
		Ip.Equals(other.Ip) && Port == other.Port && FlowInfo == other.FlowInfo && ScopeId == other.ScopeId;

	public override bool Equals(object? obj) => obj is SocketAddrV6 other && Equals(other);

	public override int GetHashCode() => (Ip, Port, FlowInfo, ScopeId).GetHashCode();
}

/// A socket address of either family, as Rust's `SocketAddr`: exactly one of `V4` and `V6`.
public readonly struct SocketAddr : IEquatable<SocketAddr>
{
	// One family at a time, so `default` is 0.0.0.0:0, as Rust holds no address of neither.
	readonly SocketAddrV4 v4;
	readonly SocketAddrV6 v6;
	readonly bool isV6;

	public SocketAddrV4? V4 => isV6 ? null : v4;
	public SocketAddrV6? V6 => isV6 ? v6 : null;

	public SocketAddr(SocketAddrV4 v4)
	{
		this.v4 = v4;
		v6 = default;
		isV6 = false;
	}

	public SocketAddr(SocketAddrV6 v6)
	{
		v4 = default;
		this.v6 = v6;
		isV6 = true;
	}

	/// `ip` at `port`, with no flow label or scope for IPv6, as Rust's `SocketAddr::new`.
	public SocketAddr(IpAddr ip, ushort port)
	{
		if (ip.V6 is Ipv6Addr ip6)
		{
			v4 = default;
			v6 = new SocketAddrV6(ip6, port);
			isV6 = true;
		}
		else
		{
			v4 = new SocketAddrV4(ip.V4!.Value, port);
			v6 = default;
			isV6 = false;
		}
	}

	public static implicit operator SocketAddr(SocketAddrV4 v4) => new SocketAddr(v4);

	public static implicit operator SocketAddr(SocketAddrV6 v6) => new SocketAddr(v6);

	/// Its port.
	public ushort Port => V6 is SocketAddrV6 v6 ? v6.Port : V4!.Value.Port;

	public override string ToString() => V6 is SocketAddrV6 v6 ? v6.ToString() : V4!.Value.ToString();

	public bool Equals(SocketAddr other) => V4.Equals(other.V4) && V6.Equals(other.V6);

	public override bool Equals(object? obj) => obj is SocketAddr other && Equals(other);

	public override int GetHashCode() => (V4, V6).GetHashCode();
}

/// A waker Rust returned: `Wake` wakes its task from any thread, any number of times, and
/// `Dispose`, or the garbage collector, drops it once.
public sealed unsafe class Waker : IDisposable
{
	CWaker waker;

	/// Two per `Wake` in progress, plus one once disposed: the last of them to end drops the
	/// C waker, so a dispose racing a wake never frees what the wake reads.
	int state;

	/// Set once the C waker dropped.
	int freed;

	internal Waker(CWaker waker)
	{
		this.waker = waker;
	}

	public void Wake()
	{
		if ((Interlocked.Add(ref state, 2) & 1) != 0)
		{
			release();
			throw new ObjectDisposedException(nameof(Waker));
		}
		try
		{
			Ffi.Wake(waker);
		}
		finally
		{
			release();
		}
	}

	void release()
	{
		if (Interlocked.Add(ref state, -2) == 1)
		{
			drop();
		}
	}

	void drop()
	{
		if (Interlocked.Exchange(ref freed, 1) == 0)
		{
			Ffi.Drop(waker);
		}
	}

	/// The C waker of a second owner, for a call that takes one: it holds the C waker as a
	/// wake in progress does, until Rust drops it, so a dispose of this one leaves it valid.
	internal CWaker Lower()
	{
		int n;
		do
		{
			n = Volatile.Read(ref state);
			if ((n & 1) != 0)
			{
				throw new ObjectDisposedException(nameof(Waker));
			}
		}
		while (Interlocked.CompareExchange(ref state, n + 2, n) != n);
		return new CWaker { wake = Callbacks.PendingWake, drop = Callbacks.PendingDrop, data = Ffi.Give(new Owner(this)) };
	}

	/// A second owner Rust holds.
	sealed class Owner : IWakeable
	{
		readonly Waker waker;

		internal Owner(Waker waker)
		{
			this.waker = waker;
		}

		public void Wake() => Ffi.Wake(waker.waker);

		public void Dropped() => waker.release();
	}

	public void Dispose()
	{
		int n;
		do
		{
			n = Volatile.Read(ref state);
			if ((n & 1) != 0)
			{
				return;
			}
		}
		while (Interlocked.CompareExchange(ref state, n | 1, n) != n);
		GC.SuppressFinalize(this);
		if (n == 0)
		{
			drop();
		}
	}

	~Waker() => drop();
}

/// What a call of a Rust function throws for a `Result`'s error: `Error` holds it, and the
/// message is its `Display` where it has one.
public abstract class RustException : Exception
{
	protected RustException(string message) : base(message)
	{
	}
}

/// What a call of a Rust function throws for an `Err(())`, whose error holds nothing.
public sealed class UnitException : RustException
{
	public UnitException() : base("()")
	{
	}
}

/// Bytes Rust reads and seeks, as its `Read + Seek`: lent for the call it is passed to, which
/// Rust calls only during that call, from any thread. An `IOException` either method throws
/// reaches Rust as an `io::Error` of its message; anything else it throws aborts.
public interface ISeekableReader
{
	/// Reads up to `buffer.Length` bytes into `buffer`, returning how many: 0 only at the end.
	int Read(Span<byte> buffer);

	/// Moves to `offset` from `origin`, returning the position from the start. From
	/// `SeekOrigin.Begin`, `offset` holds a `u64`'s 64 bits, so one past `long.MaxValue` is negative.
	ulong Seek(long offset, SeekOrigin origin);
}

/// A `Stream` as Rust reads and seeks it, which must be readable and seekable.
public sealed class SeekableStream : ISeekableReader
{
	readonly Stream stream;

	public SeekableStream(Stream stream)
	{
		if (!stream.CanRead || !stream.CanSeek)
		{
			throw new ArgumentException("Rust reads and seeks the stream, which must allow both", nameof(stream));
		}
		this.stream = stream;
	}

	public int Read(Span<byte> buffer) => stream.Read(buffer);

	public ulong Seek(long offset, SeekOrigin origin)
	{
		// A `u64` past `long.MaxValue`, which no `Stream` takes.
		if (origin == SeekOrigin.Begin && offset < 0)
		{
			throw new IOException("a seek past the largest position a Stream takes");
		}
		return (ulong)stream.Seek(offset, origin);
	}

}

// Not unsafe, as an async method may not be.
public static partial class Ffi
{
	/// What `task`, failed or cancelled, threw, rethrown by an `async` method, which keeps a
	/// cancellation's own exception as the pending path's does.
	static async Task<T> Rethrown<T>(Task task)
	{
		await task.ConfigureAwait(false);
		throw new InvalidOperationException("a payload's failed task completed");
	}

	/// Each item of a Rust stream, as C# iterates one, by its `next`.
	public static class Streams
	{
		public static async IAsyncEnumerator<T> Classes<T>(Func<CancellationToken, ValueTask<T?>> next, CancellationToken token)
			where T : class
		{
			while (await next(token).ConfigureAwait(false) is T item)
			{
				yield return item;
			}
		}

		public static async IAsyncEnumerator<T> Structs<T>(Func<CancellationToken, ValueTask<T?>> next, CancellationToken token)
			where T : struct
		{
			while (await next(token).ConfigureAwait(false) is T item)
			{
				yield return item;
			}
		}
	}

}

public static unsafe partial class Ffi
{
	/// What a waker Rust holds wakes.
	internal interface IWakeable
	{
		void Wake();

		/// Rust dropped the waker.
		void Dropped();
	}

	/// A Rust future C# awaits as a `ValueTask`: polled again on the caller's
	/// `SynchronizationContext`, or the thread pool without one, after each wake, never inside it.
	public abstract unsafe class Pending<T> : IValueTaskSource<T>, IValueTaskSource, IWakeable
	{
		ManualResetValueTaskSourceCore<T> core;

		/// The C future, until it finishes or is freed.
		IntPtr future;

		/// `Idle`, `Polling`, `Woken`, a poll scheduled, or `Done`.
		int state;
		const int Idle = 0, Polling = 1, Woken = 2, Scheduled = 3, Done = 4;

		/// The waker each poll passes, the same one each time, which Rust drops once.
		CWaker waker;

		/// Whether a poll passed the waker, so Rust drops it rather than this.
		bool given;

		SynchronizationContext? context;
		CancellationTokenRegistration cancel;
		readonly object gate = new object();

		/// Whether Rust is polling the future now, under the gate.
		bool polling;

		/// 1 once the token is cancelled, which `cancelled` is.
		int cancelling;
		CancellationToken cancelled;

		/// Polls the C future once with `waker`, writing its output or error on `READY` or `ERROR`.
		protected abstract int Poll(IntPtr future, CWaker waker, out T value, out Exception? error);

		/// Frees the C future.
		protected abstract void Free(IntPtr future);

		/// Awaits `future`, which its first poll left pending; cancelling `token` frees it.
		public ValueTask<T> Start(IntPtr future, CancellationToken token)
		{
			Begin(future, token);
			return new ValueTask<T>(this, core.Version);
		}

		/// [`Start`] for a future of `()`.
		public ValueTask StartVoid(IntPtr future, CancellationToken token)
		{
			Begin(future, token);
			return new ValueTask(this, core.Version);
		}

		void Begin(IntPtr future, CancellationToken token)
		{
			this.future = future;
			core.RunContinuationsAsynchronously = true;
			context = SynchronizationContext.Current;
			waker = new CWaker { wake = Callbacks.PendingWake, drop = Callbacks.PendingDrop, data = Ffi.Give(this) };
			// A token cancelled before the call cancels a future that pended, before any poll
			// more could finish it.
			if (token.IsCancellationRequested)
			{
				Cancel(token);
				return;
			}
			// Listening before the first poll, so a cancel from another thread stops even a
			// future that wakes itself in every poll.
			if (token.CanBeCanceled)
			{
				var registration = token.Register(s => ((Pending<T>)s!).Cancel(token), this);
				lock (gate)
				{
					cancel = registration;
				}
			}
			// Rust's first poll took no waker, so this one polls again at once, with one.
			Run();
		}

		public void Dropped()
		{
		}

		/// A wake from Rust, on any thread: polls again, after any poll running now.
		public void Wake()
		{
			while (true)
			{
				var s = Volatile.Read(ref state);
				var next = s switch
				{
					Idle => Scheduled,
					Polling => Woken,
					_ => -1,
				};
				if (next < 0)
				{
					return;
				}
				if (Interlocked.CompareExchange(ref state, next, s) == s)
				{
					if (next == Scheduled)
					{
						Schedule();
					}
					return;
				}
			}
		}

		void Schedule()
		{
			if (context != null)
			{
				context.Post(s => ((Pending<T>)s!).Run(), this);
			}
			else
			{
				ThreadPool.UnsafeQueueUserWorkItem(s => ((Pending<T>)s!).Run(), this);
			}
		}

		void Run()
		{
			CancellationTokenRegistration? done = null;
			bool again;
			lock (gate)
			{
				again = Step(ref done);
			}
			// Outside the gate, as disposing waits for a cancel running now, which takes it.
			done?.Dispose();
			Cancelled();
			if (again)
			{
				Schedule();
			}
		}

		/// Polls the future under the gate while it is live and woken during its poll, setting
		/// `done` to the cancel to stop once it finished, and returning whether to poll again on
		/// a later turn of the caller's context.
		bool Step(ref CancellationTokenRegistration? done)
		{
			while (future != IntPtr.Zero)
			{
				Volatile.Write(ref state, Polling);
				int poll;
				T value;
				Exception? error;
				given = true;
				// A cancel while Rust polls, from a callback on this thread or on Rust's home,
				// leaves the future to this poll rather than freeing it under Rust or waiting on
				// the gate.
				polling = true;
				try
				{
					poll = Poll(future, waker, out value, out error);
				}
				catch (Exception e)
				{
					polling = false;
					done = Finish();
					core.SetException(e);
					return false;
				}
				polling = false;
				if (poll == Ffi.PollPending)
				{
					// A wake during the poll polls again, as it may have come before Rust
					// registered the waker, unless a cancel came, which `Run` carries out once it
					// lets go. With a context, on a later turn of it, which keeps its thread and
					// lets its other work run between a future's polls; without one, here, as
					// a future that is not `Send` stays on this thread.
					if (Interlocked.CompareExchange(ref state, Idle, Polling) == Polling
						|| Interlocked.CompareExchange(ref cancelling, 0, 0) == 1)
					{
						return false;
					}
					if (context != null)
					{
						Volatile.Write(ref state, Scheduled);
						return true;
					}
					continue;
				}
				done = Finish();
				if (poll == Ffi.PollReady)
				{
					core.SetResult(value);
				}
				else
				{
					core.SetException(error!);
				}
				return false;
			}
			return false;
		}

		/// Frees the finished future, which drops the waker, returning the cancel to stop.
		CancellationTokenRegistration Finish()
		{
			Volatile.Write(ref state, Done);
			var f = future;
			future = IntPtr.Zero;
			Free(f);
			return cancel;
		}

		/// Frees the future unless it finished, which cancels it in Rust and loses nothing.
		void Cancel(CancellationToken token)
		{
			cancelled = token;
			Interlocked.Exchange(ref cancelling, 1);
			Cancelled();
		}

		/// Carries out a cancel once no poll runs, never waiting for one: whoever holds the gate
		/// calls this again once it lets go, and the fenced read here pairs with `Cancel`'s write.
		void Cancelled()
		{
			if (Interlocked.CompareExchange(ref cancelling, 0, 0) == 0 || !Monitor.TryEnter(gate))
			{
				return;
			}
			try
			{
				if (polling || future == IntPtr.Zero)
				{
					return;
				}
				var f = future;
				future = IntPtr.Zero;
				Volatile.Write(ref state, Done);
				Free(f);
				if (!given)
				{
					Ffi.Release(waker.data);
				}
				core.SetException(new OperationCanceledException(cancelled));
			}
			finally
			{
				Monitor.Exit(gate);
			}
		}

		public T GetResult(short token) => core.GetResult(token);

		void IValueTaskSource.GetResult(short token) => core.GetResult(token);

		public ValueTaskSourceStatus GetStatus(short token) => core.GetStatus(token);

		public void OnCompleted(Action<object?> continuation, object? state, short token, ValueTaskSourceOnCompletedFlags flags) =>
			core.OnCompleted(continuation, state, token, flags);
	}

	/// A future C# implements, which Rust polls from any thread until it is done, and frees.
	internal sealed unsafe class ForeignFuture
	{
		readonly Func<CancellationToken, Task> run;
		readonly CancellationTokenSource cancel = new CancellationTokenSource();
		Task? task;

		/// The task `run` returned, once it has: `task`, `Task.Run`'s proxy of it, holds no output.
		Task? returned;
		CWaker waker;
		bool hasWaker;

		/// Whether the task wakes the latest waker once it ends, which one continuation does.
		bool watched;

		/// For a future of a value, what sets the task it ended with in the slot of a ready poll.
		readonly Action<IntPtr, Task>? set;

		internal ForeignFuture(Func<CancellationToken, Task> run, Action<IntPtr, Task>? set = null)
		{
			this.run = run;
			this.set = set;
		}

		/// Polls the task, which aborts once done unless it ran to completion. With `payload`,
		/// it writes the finished task there instead, whatever its end, which the payload holds;
		/// for a future of a value, it hands it to `set`, with `slot`.
		internal bool Poll(CWaker w, CPayload* payload = null, void* slot = null)
		{
			lock (this)
			{
				if (task == null)
				{
					task = Task.Run(() => returned = run(cancel.Token));
					// `Run`'s proxy faults with the task `run` returned, whose own fault the payload
					// or the setter carries: observed here, so a fault the caller already caught, or one
					// in a payload Rust drops, never reaches `TaskScheduler.UnobservedTaskException`.
					if (payload != null || set != null)
					{
						task.ContinueWith(static t => _ = t.Exception, CancellationToken.None, TaskContinuationOptions.OnlyOnFaulted | TaskContinuationOptions.ExecuteSynchronously, TaskScheduler.Default);
					}
				}
				if (hasWaker)
				{
					Ffi.Drop(waker);
				}
				waker = w;
				hasWaker = true;
				if (task.IsCompleted)
				{
					if (set != null)
					{
						set((IntPtr)slot, returned ?? task);
					}
					else if (payload == null)
					{
						Check(task);
					}
					else
					{
						// The task `run` returned, which holds its output, or `Run`'s, which holds the
						// exception `run` threw before returning one.
						*payload = new CPayload { data = Give(returned ?? task), free = Callbacks.PayloadFree, tag = PayloadTag };
					}
					return true;
				}
				if (watched)
				{
					return false;
				}
				watched = true;
			}
			task.ContinueWith((_, s) => ((ForeignFuture)s!).Woken(), this, TaskScheduler.Default);
			return false;
		}

		void Woken()
		{
			lock (this)
			{
				if (hasWaker)
				{
					Ffi.Wake(waker);
				}
			}
		}

		/// Aborts unless `task` ran to completion: one cancelled by a token of its own never
		/// finished, so Rust may not take it as done.
		static void Check(Task task)
		{
			if (task.Status != TaskStatus.RanToCompletion)
			{
				Ffi.Abort("a future C# implements threw or was cancelled", task.Exception);
			}
		}

		internal void Free()
		{
			lock (this)
			{
				cancel.Cancel();
				if (hasWaker)
				{
					hasWaker = false;
					Ffi.Drop(waker);
				}
			}
		}
	}

	/// The C functions Rust calls into C#'s runtime through: each an `UnmanagedCallersOnly`
	/// method's address on .NET, and under Unity's IL2CPP, which has none, a delegate's, kept
	/// alive here, whose method is marked `MonoPInvokeCallback`.
	public static unsafe class Callbacks
	{
#if !NET
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate void DataFn(void* data);
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate byte FuturePollFn(void* data, CWaker waker);
		static readonly DataFn actionWake = ActionWakeImpl, actionDrop = ActionDropImpl, pendingWake = PendingWakeImpl, pendingDrop = PendingDropImpl, futureFree = FutureFreeImpl, release = ReleaseImpl, commit = CommitImpl;
		static readonly FuturePollFn futurePoll = FuturePollImpl;
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate byte PayloadPollFn(void* data, CWaker waker, CPayload* payload);
		static readonly PayloadPollFn payloadPoll = PayloadPollImpl;
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate byte SlotPollFn(void* data, CWaker waker, void* slot);
		static readonly SlotPollFn slotPoll = SlotPollImpl;
		internal static readonly IntPtr SlotPoll = Marshal.GetFunctionPointerForDelegate(slotPoll);
		static readonly DataFn payloadFree = PayloadFreeImpl;
		internal static readonly IntPtr PayloadPoll = Marshal.GetFunctionPointerForDelegate(payloadPoll);
		internal static readonly IntPtr PayloadFree = Marshal.GetFunctionPointerForDelegate(payloadFree);
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate void* ShareFn(void* owner);
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate Buf ViewFn(void* owner);
		static readonly DataFn copiedFree = CopiedFreeImpl;
		static readonly ShareFn copiedShare = CopiedShareImpl;
		static readonly ViewFn copiedView = CopiedViewImpl;
		internal static readonly IntPtr CopiedFree = Marshal.GetFunctionPointerForDelegate(copiedFree);
		internal static readonly IntPtr CopiedShare = Marshal.GetFunctionPointerForDelegate(copiedShare);
		internal static readonly IntPtr CopiedView = Marshal.GetFunctionPointerForDelegate(copiedView);
		internal static readonly IntPtr ActionWake = Marshal.GetFunctionPointerForDelegate(actionWake);
		internal static readonly IntPtr ActionDrop = Marshal.GetFunctionPointerForDelegate(actionDrop);
		internal static readonly IntPtr PendingWake = Marshal.GetFunctionPointerForDelegate(pendingWake);
		internal static readonly IntPtr PendingDrop = Marshal.GetFunctionPointerForDelegate(pendingDrop);
		internal static readonly IntPtr FuturePoll = Marshal.GetFunctionPointerForDelegate(futurePoll);
		internal static readonly IntPtr FutureFree = Marshal.GetFunctionPointerForDelegate(futureFree);
		public static readonly IntPtr Release = Marshal.GetFunctionPointerForDelegate(release);
		internal static readonly IntPtr Commit = Marshal.GetFunctionPointerForDelegate(commit);
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate byte ReadFn(void* data, byte* buf, nuint len, nuint* n, Buf* err);
		[UnmanagedFunctionPointer(CallingConvention.Cdecl)]
		internal delegate byte SeekFn(void* data, int whence, long offset, ulong* position, Buf* err);
		static readonly ReadFn readerRead = ReaderReadImpl;
		static readonly SeekFn readerSeek = ReaderSeekImpl;
		internal static readonly IntPtr ReaderRead = Marshal.GetFunctionPointerForDelegate(readerRead);
		internal static readonly IntPtr ReaderSeek = Marshal.GetFunctionPointerForDelegate(readerSeek);
#else
		internal static readonly IntPtr ActionWake = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&ActionWakeImpl;
		internal static readonly IntPtr ActionDrop = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&ActionDropImpl;
		internal static readonly IntPtr PendingWake = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&PendingWakeImpl;
		internal static readonly IntPtr PendingDrop = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&PendingDropImpl;
		internal static readonly IntPtr FuturePoll = (IntPtr)(delegate* unmanaged[Cdecl]<void*, CWaker, byte>)&FuturePollImpl;
		internal static readonly IntPtr FutureFree = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&FutureFreeImpl;
		internal static readonly IntPtr PayloadPoll = (IntPtr)(delegate* unmanaged[Cdecl]<void*, CWaker, CPayload*, byte>)&PayloadPollImpl;
		internal static readonly IntPtr SlotPoll = (IntPtr)(delegate* unmanaged[Cdecl]<void*, CWaker, void*, byte>)&SlotPollImpl;
		internal static readonly IntPtr PayloadFree = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&PayloadFreeImpl;
		public static readonly IntPtr Release = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&ReleaseImpl;
		internal static readonly IntPtr Commit = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&CommitImpl;
		internal static readonly IntPtr ReaderRead = (IntPtr)(delegate* unmanaged[Cdecl]<void*, byte*, nuint, nuint*, Buf*, byte>)&ReaderReadImpl;
		internal static readonly IntPtr ReaderSeek = (IntPtr)(delegate* unmanaged[Cdecl]<void*, int, long, ulong*, Buf*, byte>)&ReaderSeekImpl;
		internal static readonly IntPtr CopiedFree = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&CopiedFreeImpl;
		internal static readonly IntPtr CopiedShare = (IntPtr)(delegate* unmanaged[Cdecl]<void*, void*>)&CopiedShareImpl;
		internal static readonly IntPtr CopiedView = (IntPtr)(delegate* unmanaged[Cdecl]<void*, Buf>)&CopiedViewImpl;
#endif

		/// Frees one owner of bytes C# copied for Rust, and the bytes with the last.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void CopiedFreeImpl(void* owner)
		{
			if (Interlocked.Decrement(ref ((CopiedOwner*)owner)->owners) == 0)
			{
				Marshal.FreeHGlobal((IntPtr)owner);
			}
		}

		/// A second owner of the same bytes: the same block, counted once more.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(ShareFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void* CopiedShareImpl(void* owner)
		{
			Interlocked.Increment(ref ((CopiedOwner*)owner)->owners);
			return owner;
		}

		/// All of the bytes an owner holds, still its own.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(ViewFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static Buf CopiedViewImpl(void* owner)
		{
			var o = (CopiedOwner*)owner;
			return new Buf { ptr = (byte*)(o + 1), len = o->len, owner = owner };
		}

		/// Reads at most `len` bytes into `buf`, as Rust's `Read::read`; an `IOException` is
		/// Rust's `io::Error` of its message, and any other exception aborts.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(ReadFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static byte ReaderReadImpl(void* data, byte* buf, nuint len, nuint* n, Buf* err)
		{
			try
			{
				var span = new Span<byte>(buf, (int)Math.Min(len, (nuint)int.MaxValue));
				var read = Ffi.Held<ISeekableReader>(data).Read(span);
				if (read < 0 || read > span.Length)
				{
					throw new InvalidOperationException("a read of " + span.Length + " bytes returned " + read);
				}
				*n = (nuint)read;
				return 1;
			}
			catch (IOException e)
			{
				*err = Ffi.Message(e.Message);
				return 0;
			}
			catch (Exception e)
			{
				Ffi.Abort("a reader's read: a call into C# threw", e);
				return 0;
			}
		}

		/// Seeks as Rust's `Seek::seek`: `whence` is `SEEK_SET`, whose offset's bits are a `u64`,
		/// `SEEK_CUR`, or `SEEK_END`.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(SeekFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static byte ReaderSeekImpl(void* data, int whence, long offset, ulong* position, Buf* err)
		{
			try
			{
				var origin = whence switch
				{
					0 => SeekOrigin.Begin,
					1 => SeekOrigin.Current,
					_ => SeekOrigin.End,
				};
				*position = Ffi.Held<ISeekableReader>(data).Seek(offset, origin);
				return 1;
			}
			catch (IOException e)
			{
				*err = Ffi.Message(e.Message);
				return 0;
			}
			catch (Exception e)
			{
				Ffi.Abort("a reader's seek: a call into C# threw", e);
				return 0;
			}
		}

#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void ActionWakeImpl(void* data)
		{
			try
			{
				Ffi.Held<Action>(data)();
			}
			catch (Exception e)
			{
				Ffi.Abort("a waker threw", e);
			}
		}

#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void ActionDropImpl(void* data) => Ffi.Release(data);

	/// Stores a disposing handle's state closed once Rust's drop can no longer fail, before
		/// the value's `Drop` runs, so a dispose waiting on it returns.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void CommitImpl(void* data) => Volatile.Write(ref *(long*)data, 1);

#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void ReleaseImpl(void* data)
		{
			var target = GCHandle.FromIntPtr((IntPtr)data).Target;
			Ffi.Release(data);
			if (target is IDisposable disposable)
			{
				try
				{
					disposable.Dispose();
				}
				catch (Exception e)
				{
					Ffi.Abort("an implementation's Dispose threw", e);
				}
			}
		}

#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void PendingWakeImpl(void* data) => ((IWakeable)GCHandle.FromIntPtr((IntPtr)data).Target!).Wake();

#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void PendingDropImpl(void* data)
		{
			var target = (IWakeable)GCHandle.FromIntPtr((IntPtr)data).Target!;
			Ffi.Release(data);
			try
			{
				target.Dropped();
			}
			catch (Exception e)
			{
				Ffi.Abort("a waker's drop threw", e);
			}
		}

#if !NET
		[AOT.MonoPInvokeCallback(typeof(FuturePollFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static byte FuturePollImpl(void* data, CWaker waker)
		{
			try
			{
				return Ffi.Held<ForeignFuture>(data).Poll(waker) ? (byte)1 : (byte)0;
			}
			catch (Exception e)
			{
				Ffi.Abort("a future C# implements threw", e);
				return 0;
			}
		}

#if !NET
		[AOT.MonoPInvokeCallback(typeof(PayloadPollFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static byte PayloadPollImpl(void* data, CWaker waker, CPayload* payload)
		{
			try
			{
				return Ffi.Held<ForeignFuture>(data).Poll(waker, payload) ? (byte)1 : (byte)0;
			}
			catch (Exception e)
			{
				Ffi.Abort("a future C# implements threw", e);
				return 0;
			}
		}

#if !NET
		[AOT.MonoPInvokeCallback(typeof(SlotPollFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static byte SlotPollImpl(void* data, CWaker waker, void* slot)
		{
			try
			{
				return Ffi.Held<ForeignFuture>(data).Poll(waker, null, slot) ? (byte)1 : (byte)0;
			}
			catch (Exception e)
			{
				Ffi.Abort("a future C# implements threw", e);
				return 0;
			}
		}

		/// Frees a payload Rust never handed back, from any thread: its task, whatever it holds,
		/// is left to the collector, as dropping a value is in C#.
#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void PayloadFreeImpl(void* data) => Ffi.Release(data);

#if !NET
		[AOT.MonoPInvokeCallback(typeof(DataFn))]
#else
		[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
#endif
		static void FutureFreeImpl(void* data)
		{
			Ffi.Held<ForeignFuture>(data).Free();
			Ffi.Release(data);
		}
	}
}
}

#if !NET
namespace AOT
{
	/// Marks a method Rust calls through a kept delegate's address, which Unity's IL2CPP finds
	/// by this name and compiles a native entry for, as it does Unity's own attribute.
	[System.AttributeUsage(System.AttributeTargets.Method)]
	internal sealed class MonoPInvokeCallbackAttribute : System.Attribute
	{
		public MonoPInvokeCallbackAttribute(System.Type type)
		{
		}
	}
}
#endif
