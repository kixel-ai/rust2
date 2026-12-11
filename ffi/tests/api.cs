// The api fixture driven from C#: the transcript, which `fixtures.rs` generates as the
// other half of `Script`, then what only C# says, each a case of its own.
#nullable enable
// `api` aliases the namespace as Rust spells the crate.
#pragma warning disable CS8981

using System;
using System.Collections.Generic;
using System.IO;
using System.Buffers;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using api = Api;
using std = Rust2.Std;

/// Keeps even levels, as each language's implementation does, and says when Rust drops it.
sealed class Print : api.Log, IDisposable
{
	public bool Log(byte level, std.Str line)
	{
		Console.WriteLine($"log {level} {line}");
		return level % 2 == 0;
	}

	public void Dispose() => Console.WriteLine("freed");
}

/// An edit history whose methods each return their own digit.
sealed class Edits : api.Undo
{
	public uint Delete(uint n) => n - 1;

	public uint Free() => 2;

	public byte Type() => 3;
}

/// A log calling `f` for each line, keeping none.
sealed class CountLog : api.Log
{
	readonly Action f;

	public CountLog(Action f) => this.f = f;

	public bool Log(byte level, std.Str line)
	{
		f();
		return false;
	}
}

/// A context that runs what is posted to it on its one thread, in order, as a UI's does.
sealed class Loop : SynchronizationContext
{
	readonly Queue<(SendOrPostCallback, object?)> posted = new Queue<(SendOrPostCallback, object?)>();

	public override void Post(SendOrPostCallback d, object? state)
	{
		lock (posted)
		{
			posted.Enqueue((d, state));
		}
	}

	/// Runs `start` under this context on this thread, then what it posts until none is left.
	public void Run(Action start)
	{
		SetSynchronizationContext(this);
		start();
		while (true)
		{
			(SendOrPostCallback, object?) next;
			lock (posted)
			{
				if (!posted.TryDequeue(out next))
				{
					return;
				}
			}
			next.Item1(next.Item2);
		}
	}
}

/// A reader whose reads fail, and each seek lands at 0.
sealed class Broken : std.ISeekableReader
{
	public int Read(Span<byte> buffer) => throw new IOException("broken");

	public ulong Seek(long offset, SeekOrigin origin) => 0;
}

/// A reader that seeks anywhere, and is empty there.
sealed class Far : std.ISeekableReader
{
	public int Read(Span<byte> buffer) => 0;

	public ulong Seek(long offset, SeekOrigin origin) => origin == SeekOrigin.Begin ? unchecked((ulong)offset) : 0;
}

/// A reader whose seek throws what is no I/O error.
sealed class Thrower : std.ISeekableReader
{
	public int Read(Span<byte> buffer) => 0;

	public ulong Seek(long offset, SeekOrigin origin) => throw new InvalidOperationException("a seek failed");
}

static partial class Script
{
	static int Main(string[] args)
	{
		Console.OutputEncoding = new UTF8Encoding(false);
		// Rust's `println!` ends a line with LF alone, on Windows too.
		Console.Out.NewLine = "\n";
		if (args.Length == 0 || args[0] != "batch")
			return Run(args);
		// Each case named after `batch`, in one runtime, each after a line naming it, which
		// the test splits what they print by.
		foreach (var which in args.Skip(1))
		{
			Console.WriteLine("\u001ecase " + which);
			Run(which == "transcript" ? Array.Empty<string>() : new[] { which });
		}
		return 0;
	}

	/// Runs the case `args` names, the transcript for none; a Unity player's `Boot` calls it.
	static int Run(string[] args)
	{
		// No list patterns: Unity's C# is 9.
		switch (args.Length == 1 ? args[0] : null)
		{
			case null when args.Length == 0:
				Transcript();
				break;
			case "checks":
				Checks();
				break;
			case "futures":
				Futures().GetAwaiter().GetResult();
				break;
			case "payloads":
				Payloads().GetAwaiter().GetResult();
				break;
			case "outputs":
				Outputs().GetAwaiter().GetResult();
				break;
			case string which:
				Fail(which);
				break;
			default:
				Check(false, "no case " + string.Join(" ", args));
				break;
		}
		Console.Out.Flush();
		return 0;
	}

	/// Ends the process with its code. A Unity player's `Boot` sets its own, as IL2CPP's
	/// `Environment.Exit` hangs on the thread that loads the scene.
	static Action<int> exit = Environment.Exit;

	static void Check(bool ok, string what)
	{
		if (!ok)
		{
			Console.Error.WriteLine("failed: " + what);
			exit(1);
		}
	}

	/// `f` throws a `T`, whose message `test` accepts.
	static void Throws<T>(Action f, string what, Func<T, bool>? test = null)
		where T : Exception
	{
		try
		{
			f();
		}
		catch (T e)
		{
			Check(test == null || test(e), $"{what}: {e.GetType().Name}: {e.Message}");
			return;
		}
		Check(false, what);
	}

	/// Waits for `done`, which another thread makes true, failing after ten seconds.
	static void Until(Func<bool> done, string what) => Check(SpinWait.SpinUntil(done, TimeSpan.FromSeconds(10)), what);

	static T Within<T>(ValueTask<T> task, string what)
	{
		var t = task.AsTask();
		Check(t.Wait(TimeSpan.FromSeconds(10)), what);
		return t.Result;
	}

	/// `task`'s value, failing after ten seconds, as .NET Standard 2.1 has no `WaitAsync`.
	static async Task<T> Bounded<T>(Task<T> task)
	{
		Check(await Task.WhenAny(task, Task.Delay(TimeSpan.FromSeconds(10))) == task, "a task ends within ten seconds");
		return await task;
	}

	static byte[] Utf8(string text) => Encoding.UTF8.GetBytes(text);

	static string _Hex(ReadOnlySpan<byte> bytes)
	{
		var out_ = new StringBuilder();
		foreach (var b in bytes)
		{
			out_.Append(b.ToString("x2"));
		}
		return out_.ToString();
	}

	static string Hex(std.Bytes bytes) => _Hex(bytes.Span);

	static string Hex(api.ArrayU8x4 bytes) => _Hex(bytes.ToArray());

	/// A path's bytes as Rust's `escape_ascii` prints them.
	static string Escaped(std.PathBuf path)
	{
		var out_ = new StringBuilder();
		foreach (var b in path.Bytes.Span)
		{
			switch (b)
			{
				case 0x09:
					out_.Append("\\t");
					break;
				case 0x0d:
					out_.Append("\\r");
					break;
				case 0x0a:
					out_.Append("\\n");
					break;
				case 0x5c or 0x27 or 0x22:
					out_.Append('\\').Append((char)b);
					break;
				case >= 0x20 and < 0x7f:
					out_.Append((char)b);
					break;
				default:
					out_.Append("\\x").Append(b.ToString("x2"));
					break;
			}
		}
		return out_.ToString();
	}

	static string PathHex(std.PathBuf path) => _Hex(path.Bytes.Span);

	/// A duration as its seconds and nine digits of nanoseconds.
	static string Seconds(std.Duration d) => $"{d.Secs}.{d.Nanos:D9}";

	/// A duration in whole milliseconds, cut to a `u64` as Rust's `as` does.
	static ulong Millis(std.Duration d) => unchecked(d.Secs * 1000UL + d.Nanos / 1000000);

	static uint Code(std.Scalar c) => c.Value;

	static T[] Reversed<T>(T[] list) => list.Reverse().ToArray();

	static ulong[] F64Bits(double[] floats) => floats.Select(DoubleBits).ToArray();

	/// A double's bits, as .NET Standard 2.1 has no `DoubleToUInt64Bits`.
	static ulong DoubleBits(double f) => unchecked((ulong)BitConverter.DoubleToInt64Bits(f));

	/// A socket address as its IP's bytes in hex, its port, flow label, and scope, each
	/// IPv6's alone, apart by colons.
	static string SocketHex(std.SocketAddr addr) => addr.V6 is std.SocketAddrV6 v6
		? $"{_Hex(v6.Ip.Octets())}:{v6.Port}:{v6.FlowInfo}:{v6.ScopeId}"
		: $"{_Hex(addr.V4!.Value.Ip.Octets())}:{addr.V4!.Value.Port}";

	/// An address's bytes in hex, so the length shows its family.
	static string IpHex(std.IpAddr ip) => ip.V6 is std.Ipv6Addr v6 ? _Hex(v6.Octets()) : _Hex(ip.V4!.Value.Octets());

	/// A path no Rust string spells: bytes that are not UTF-8, or on Windows, WTF-8's lone
	/// surrogate.
	static std.PathBuf Unspelled() =>
		RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? new std.PathBuf(new byte[] { 0xed, 0xa0, 0x80 }) : api.Lib.Stray();

	/// Print each of `n`'s lists, its floats as their bits.
	static void Numbers(std.Str what, api.Numbers n)
	{
		static string Of<T>(IEnumerable<T> items) => "[" + string.Join(", ", items) + "]";
		Console.WriteLine($"{what} u16 {Of(n.U16s)}");
		Console.WriteLine($"{what} u32 {Of(n.U32s)}");
		Console.WriteLine($"{what} u64 {Of(n.U64s)}");
		Console.WriteLine($"{what} i8 {Of(n.I8s)}");
		Console.WriteLine($"{what} i16 {Of(n.I16s)}");
		Console.WriteLine($"{what} i32 {Of(n.I32s)}");
		Console.WriteLine($"{what} i64 {Of(n.I64s)}");
		Console.WriteLine($"{what} f32 {Of(n.F32s.Select(f => unchecked((uint)BitConverter.SingleToInt32Bits(f))))}");
		Console.WriteLine($"{what} f64 {Of(n.F64s.Select(DoubleBits))}");
		Console.WriteLine($"{what} some {(n.Some is int[] some ? $"Some({Of(some)})" : "None")}");
	}

	/// A channel's futures, each awaited as a `ValueTask`.
	static void Channel()
	{
		using var channel = api.Channel.New();
		var wakes = 0;
		// Polled at the call, it pends, and the send's wake polls it again on the pool.
		var recv = channel.Recv();
		Console.WriteLine($"recv pending {_Bool(!recv.IsCompleted)}");
		channel.Send(Utf8("hi"));
		var got = Within(recv, "a send wakes a recv");
		wakes++;
		Console.WriteLine($"woken {wakes}");
		Console.WriteLine($"recv {_Text(got)}");
		channel.Send(Array.Empty<byte>());
		try
		{
			Console.WriteLine($"nonempty {_Block(channel.RecvNonempty()).Length}");
		}
		catch (api.ErrorException e)
		{
			Console.WriteLine($"nonempty err {e.Error}");
		}
		using (var fill4 = api.Batch.New())
		using (var fill2 = api.Lib.Pair())
		{
			var filled = _Block(api.Lib.Fill4(fill4, 9)).Concat(_Block(api.Lib.Fill2(fill2, 1)));
			Console.WriteLine($"fill {string.Join(" ", filled)}");
		}
		// The send happens at the call: the task is dropped unawaited.
		_ = channel.SendLater(Utf8("eager"));
		Console.WriteLine($"recv {_Text(_Block(channel.Recv()))}");
		// The send happens at the call, and the future borrows the channel and the tag.
		Console.WriteLine($"tagged {_Block(channel.Tagged("tag"))}");
		Console.WriteLine($"itemized {_Block(channel.Itemized(new uint[] { 1, 2, 3 }))}");
		Console.WriteLine($"byte_len {_Block(api.Lib.ByteLen(Utf8("abc")))}");
		channel.Send(Utf8("sized"));
		var (payload, size) = _Block(channel.RecvSized());
		Console.WriteLine($"sized {_Text(payload)} {size}");
		// The waker moves into Rust, which keeps it until the send wakes it.
		channel.Notify(() => Interlocked.Increment(ref wakes));
		channel.Send(Utf8("rung"));
		Until(() => Volatile.Read(ref wakes) == 2, "the send wakes the waker Rust keeps");
		Console.WriteLine($"woken {wakes}");
		// A poll with no async twin is a future.
		Console.WriteLine($"take {_Text(_Block(channel.PollTake()))}");
		channel.Send(Utf8("measured"));
		Console.WriteLine($"measure {_Block(channel.PollMeasure(2))}");
		// A context is made of the waker, which Rust keeps until the send wakes it.
		channel.Listen(() => Interlocked.Increment(ref wakes));
		channel.Send(Utf8("heard"));
		Until(() => Volatile.Read(ref wakes) == 3, "the send wakes the context Rust keeps");
		Console.WriteLine($"woken {wakes}");
		// A returned waker wakes the waiter's task through Rust until it is disposed, after
		// which a wake throws.
		var waiter = api.Waiter.New(() => Interlocked.Increment(ref wakes));
		var waker = waiter.Waker();
		var context = waiter.Context();
		waker.Wake();
		context.Wake();
		waiter.Dispose();
		waker.Dispose();
		context.Dispose();
		context.Dispose();
		Throws<ObjectDisposedException>(waker.Wake, "a disposed waker throws");
		Until(() => Volatile.Read(ref wakes) == 5, "a returned waker wakes the waiter");
		Console.WriteLine($"woken {wakes}");
	}

	/// A kept closure: called again at the instant it asks for, then once its waiter wakes,
	/// failing with the exception of Rust's error.
	static void Drive()
	{
		var start = api.Moment.New(0, 1000) ?? throw _None();
		var calls = 0;
		var stopped = Within(
			api.Lib.Drive(
				start,
				(now, waiter) =>
				{
					calls++;
					switch (calls)
					{
						case 1:
							return now.After(5);
						case 2:
							Console.WriteLine($"drive {now.Millis() - start.Millis()}");
							using (var waker = waiter.Waker())
							{
								waker.Wake();
							}
							return null;
						default:
							throw new api.StringException($"stopped after {calls}");
					}
				}
			),
			"a kept closure wakes its future"
		);
		Console.WriteLine($"drive {stopped}");
	}

	/// Readers the caller implements: a file through `SeekableStream`, one whose reads fail,
	/// and one that seeks past `long.MaxValue`.
	static void Readers()
	{
		var dir = Directory.CreateDirectory(Path.Combine(Path.GetTempPath(), "api" + Path.GetRandomFileName()));
		var path = Path.Combine(dir.FullName, "tail");
		File.WriteAllText(path, "hello world");
		using (var file = File.OpenRead(path))
		{
			foreach (var reader in new std.ISeekableReader[] { new std.SeekableStream(file), new Broken() })
			{
				try
				{
					var (tail, at) = api.Lib.Tail(reader, 5);
					Console.WriteLine($"tail {_Text(tail)} {at}");
				}
				catch (api.IoErrorException e)
				{
					Console.WriteLine($"tail error {e.Error}");
				}
			}
		}
		dir.Delete(true);
		// A seek from the start reaches the reader whole, past `long.MaxValue`, as `Cursor`
		// takes one.
		try
		{
			Console.WriteLine($"sought {api.Lib.SeekTo(new Far(), ulong.MaxValue)}");
		}
		catch (api.IoErrorException e)
		{
			Console.WriteLine($"sought error {e.Error}");
		}
	}

	static void Streams() => StreamsAsync().GetAwaiter().GetResult();

	/// Streams, each iterated with `await foreach`: to its end, left early, and to an error,
	/// past which the stream goes on.
	static async Task StreamsAsync()
	{
		var counts = new List<uint>();
		using (var countdown = api.Countdown.New(3))
		{
			await foreach (var count in countdown)
			{
				counts.Add(count);
			}
		}
		Console.WriteLine($"countdown {string.Join(" ", counts)}");
		// A loop left early takes nothing past the item it stopped at.
		using (var rest = api.Countdown.New(5))
		{
			await foreach (var count in rest)
			{
				if (count == 4)
				{
					break;
				}
			}
			Console.WriteLine($"countdown after break {await rest.Next()}");
		}
		// Each payload sends the next, which `!` fails and an empty one ends.
		using var channel = api.Channel.New();
		using var feed = channel.Feed();
		foreach (var first in new[] { "a", "c" })
		{
			channel.Send(Utf8(first));
			try
			{
				await foreach (var payload in feed)
				{
					Console.WriteLine($"feed {_Text(payload)}");
					var reply = _Text(payload) switch
					{
						"a" => "b",
						"b" => "!",
						_ => "",
					};
					channel.Send(Utf8(reply));
				}
				Console.WriteLine("feed end");
			}
			catch (api.ErrorException e)
			{
				Console.WriteLine($"feed error {e.Error}");
			}
		}
	}

	/// Futures of a value that is not `Send`, awaited on this thread's turn.
	static void LocalLater(api.Local local)
	{
		using (var later = _Block(api.Lib.LocalOrNewLater(local)))
		{
			Console.WriteLine($"local later {later.Bump()}");
		}
		using (var fresh = _Block(api.Lib.LocalOrNewLater(null)))
		{
			Console.WriteLine($"local later fresh {fresh.Bump()}");
		}
	}

	/// What the transcript cannot say: C#'s own checks of what Rust cannot hold, and of
	/// handles used past their life.
	static void Checks()
	{
		// A constant only some targets have is read on those, and throws on any other.
		Check(api.Lib.WORD == ~(nuint)0, "a 64-bit host has WORD");
		Throws<PlatformNotSupportedException>(() => _ = api.Lib.WASM_PAGE, "a constant only wasm32 has throws on the host", e => e.Message == "API_WASM_PAGE: it is not on this library's target");
		// A disposed handle throws C#'s own exception, naming its type.
		var counter = api.Counter.New("c", 1);
		counter.Dispose();
		counter.Dispose();
		Throws<ObjectDisposedException>(() => counter.Get(), "a disposed handle throws");
		// A string Rust cannot hold fails where it converts, not in the call.
		// Built at run time: IL2CPP keeps a literal as UTF-8, which spells no lone surrogate.
		var lead = new string((char)0xD800, 1);
		Throws<ArgumentException>(() => _ = (std.Str)lead, "a lone surrogate is no Str");
		Throws<ArgumentException>(() => _ = (std.Str)("a" + new string((char)0xDC00, 1) + lead), "a trail before a lead is no Str");
		Check(((std.Str)"\ud83d\ude00").Length == 4, "a surrogate pair is one scalar's UTF-8");
		Throws<ArgumentException>(() => std.Str.FromUtf8(new byte[] { 0xff }), "bytes that are not UTF-8 are no Str");
		Throws<ArgumentException>(() => std.Str.FromUtf8(new byte[] { 0xed, 0xa0, 0x80 }), "a surrogate's UTF-8 is no Str");
		Check(std.Str.FromUtf8(new byte[] { 0xed, 0x9f, 0xbf }).ToString() == "\ud7ff", "the scalar before the surrogates is a Str");
		Throws<FormatException>(() => Unspelled().ToText(), "a path that is not UTF-8 has no text");
		// A call taking the value disposes the handle.
		var moved = api.Counter.New("m", 0);
		moved.IntoLabel(null);
		Check(moved.IsClosed, "a call taking the value disposes the handle");
		Throws<ObjectDisposedException>(() => moved.Get(), "a moved handle throws", e => e.ObjectName == "Counter");
		// A value's zero bits are a value Rust holds.
		Check(default(api.NonZeroU64).Value == 1 && api.Lib.NextHop(default(api.NonZeroU64))?.Value == 2, "a default NonZero is one");
		Check(default(std.IpAddr).V4?.Bits == 0 && default(std.SocketAddr).V4?.Port == 0, "a default address is IPv4's unspecified one");
		// An opaque value's zero bits may not be one, so only Rust makes it.
		Throws<InvalidOperationException>(() => default(api.Moment).Millis(), "a default opaque value throws", e => e.Message == "a default Moment, which only Rust makes");
		// An array of another length, and a `Result` neither `Ok` nor `Err`, fail where they convert.
		Throws<ArgumentException>(() => api.Lib.SumThree(new ushort[] { 1, 2 }), "an array of another length throws", e => e.Message.StartsWith("a [T; 3] holds exactly 3 items, not 2"));
		Throws<InvalidOperationException>(() => api.Lib.Described(new std.Result<uint, std.Str>[] { default }), "a default Result throws");
		// A `HashMap` of `String` keys is a `Dictionary`, whose keys are equal by their UTF-8, as Rust's
		// are, so a precomposed `é` and `e` with a combining acute stay apart.
		Dictionary<std.Str, uint> counts = api.Lib.WordCounts("b a b \u00e9 e\u0301");
		Check(counts.Count == 4 && counts["b"] == 2 && counts["\u00e9"] == 1 && counts["e\u0301"] == 1, "a HashMap is a Dictionary of its pairs");
		Check(api.Lib.CountOf(new Dictionary<std.Str, uint> { ["\u00e9"] = 3, ["e\u0301"] = 5 }, "\u00e9") == 3, "a Dictionary passes as a HashMap");
		Check(std.I128.From(-(System.Numerics.BigInteger.One << 127)).ToString() == "-170141183460469231731687303715884105728", "an I128 holds i128::MIN");
		Throws<ArgumentOutOfRangeException>(() => std.I128.From(System.Numerics.BigInteger.One << 127), "an I128 holds nothing past i128::MAX");
		// An `Arc` lends its value shared, so a `&mut self` call throws; an owned handle's
		// value moves into a new one, which leaves the handle to its caller, refused.
		using (var shared = api.Lib.SharedPinboard())
		{
			Throws<InvalidOperationException>(shared.Clear, "an Arc's handle lends no &mut");
		}
		var owned = api.Pinboard.New();
		Check(!api.Lib.IsSharedPinboard(owned, "d") && !owned.IsClosed, "an owned handle's value moves into a new Arc");
		Throws<InvalidOperationException>(() => owned.Posts(), "a handle whose value moved into an Arc throws");
		owned.Dispose();
		// An ordered object orders null first, as `IComparable` asks.
		using (var pass = api.Pass.New(1))
		{
			Check(pass.CompareTo(null) > 0 && pass.CompareTo(pass) == 0, "an object orders after null");
		}
		// Rust's 64-bit hash folds to C#'s 32 bits even in a checked build, as a key.
		using (api.Plain a = api.Plain.New(7, true), b = api.Plain.New(7, true))
		{
			Check(new HashSet<api.Plain> { a }.Contains(b), "an object hashes as Rust does");
		}
		// Bytes checked as text are the converted copy, which the caller's later change leaves.
		var utf8 = new byte[] { (byte)'a' };
		var text = std.Str.FromUtf8(utf8);
		utf8[0] = 0xff;
		Check(text.ToString() == "a", "checked text keeps its bytes");
		Disposes();
		Lends();
		Raced();
	}

	static bool IsLent(std.Bytes bytes) => MemoryMarshal.TryGetMemoryManager<byte, MemoryManager<byte>>(bytes.Memory, out _);

	/// Bytes a call returns past 512 lend Rust's buffer until disposed; fewer are copied.
	static unsafe void Lends()
	{
		var big = new byte[1 << 20];
		for (var i = 0; i < big.Length; i++)
		{
			big[i] = unchecked((byte)(i * 7));
		}
		Check(!IsLent(api.Lib.Prefixed(new byte[512], null)) && IsLent(api.Lib.Prefixed(new byte[513], null)), "up to 512 bytes returned are copied");
		var lent = api.Lib.Prefixed(big, null);
		Check(IsLent(lent), "past 512 bytes returned are lent");
		Check(lent.Span.SequenceEqual(big) && lent.ToArray().AsSpan().SequenceEqual(big), "a lend reads Rust's bytes");
		Check(lent == (std.Bytes)big && lent.GetHashCode() == ((std.Bytes)big).GetHashCode(), "a lend equals and hashes by its bytes");
		// A lend passes back in place: at a call's top level, in a record, and sliced.
		Check(api.Lib.Len(lent.Span) == (nuint)big.Length, "a lend passes back");
		var back = api.Lib.LentBack(ValueTuple.Create(lent)).Item1;
		Check(back == lent, "a lend passes back in a record");
		back.Dispose();
		Check(api.Lib.LentBack(ValueTuple.Create((std.Bytes)lent.Memory.Slice(5, 3))).Item1 == new std.Bytes(big.AsMemory(5, 3)), "a slice of a lend passes back");
		// A read after dispose throws, and a second dispose does nothing.
		lent.Dispose();
		lent.Dispose();
		Throws<ObjectDisposedException>(() => _ = lent.Span.Length, "a disposed lend's view throws");
		Throws<ObjectDisposedException>(() => lent.ToArray(), "a disposed lend's copy throws");
		Throws<ObjectDisposedException>(() => api.Lib.LentBack(ValueTuple.Create(lent)), "a disposed lend passes no call");
		// A pin holds the buffer past a dispose until it is unpinned.
		var pinned = api.Lib.Prefixed(big, null);
		var pin = pinned.Memory.Pin();
		pinned.Dispose();
		Throws<ObjectDisposedException>(() => pinned.Memory.Pin(), "a disposed lend pins no more");
		Check(new ReadOnlySpan<byte>(pin.Pointer, big.Length).SequenceEqual(big), "a pin keeps a disposed lend's buffer");
		pin.Dispose();
		// The collector frees a lend no view was taken of, and leaves one that was: a view of
		// 1 MiB, which the allocator unmaps once freed, reads after its owner is unreachable.
		var view = Viewed(big);
		for (var i = 0; i < 3; i++)
		{
			GC.Collect();
			GC.WaitForPendingFinalizers();
		}
		Check(view.SequenceEqual(big), "a view outlives its lend's collection");
		var before = Environment.WorkingSet;
		for (var i = 0; i < 1000; i++)
		{
			Unviewed(big);
			if (i % 100 == 0)
			{
				GC.Collect();
				GC.WaitForPendingFinalizers();
			}
		}
		Check(Environment.WorkingSet - before < 500L << 20, "the collector frees lends no view was taken of");
	}

	[MethodImpl(MethodImplOptions.NoInlining)]
	static ReadOnlySpan<byte> Viewed(byte[] big) => api.Lib.Prefixed(big, null).Span;

	[MethodImpl(MethodImplOptions.NoInlining)]
	static void Unviewed(byte[] big) => Check(api.Lib.Prefixed(big, null).Length == big.Length, "a lend's length");

	/// A dispose drops Rust's value at once, once, and Rust refuses it under a borrow.
	static void Disposes()
	{
		var before = api.Lib.Dropped();
		var token = api.Token.New(1);
		token.Dispose();
		Check(api.Lib.Dropped() == before + 1, "a dispose drops at once");
		token.Dispose();
		Check(api.Lib.Dropped() == before + 1, "a second dispose drops nothing");
		// Refused under a Rust borrow, it leaves the object open.
		var ledger = api.Ledger.New();
		var draft = ledger.Edit();
		const string borrowed = "Ledger.Dispose: a handle is already borrowed by the value Ledger.Edit returned";
		Throws<InvalidOperationException>(ledger.Dispose, "a dispose under a borrow throws", e => e.Message == borrowed);
		// Two disposes under the borrow both throw: one meeting the other's crossing waits out
		// its refusal rather than report the object disposed.
		for (var k = 0; k < 2000; k++)
		{
			using var start = new ManualResetEventSlim();
			Exception? late = null;
			var second = new Thread(() =>
			{
				start.Wait();
				late = Caught(ledger.Dispose);
			});
			second.Start();
			start.Set();
			var first = Caught(ledger.Dispose);
			second.Join();
			foreach (var thrown in new[] { first, late })
			{
				Check(thrown is InvalidOperationException && thrown.Message == borrowed, $"racing disposes under a borrow both throw as borrowed: {first}, {late}");
			}
		}
		draft.Dispose();
		Check(ledger.Published() == 0, "a refused dispose leaves the object open");
		ledger.Dispose();
		Throws<ObjectDisposedException>(() => ledger.Published(), "a dispose after a refused one disposes");
	}

	static Exception? Caught(Action f)
	{
		try
		{
			f();
			return null;
		}
		catch (Exception e)
		{
			return e;
		}
	}

	/// A dispose racing calls on other threads: a latch's calls only borrow it, so C# counts
	/// them; a token's Rust checks.
	static void Raced()
	{
		var before = api.Lib.Dropped();
		var latch = api.Latch.Default();
		latch.Set(5);
		Race(latch, l => l.Get() == 5, "Latch.Dispose: a handle is already borrowed", null);
		Race(api.Token.New(5), t => t.Id == 5, "Token.Dispose: a handle is already borrowed", "Token.Id: a handle's value was moved out");
		Check(api.Lib.Dropped() == before + 1, "a dispose racing calls drops Rust's value once");
	}

	/// Disposes `made` while 8 threads call `call` on it: each call runs on the live value or,
	/// once it is disposed, throws `ObjectDisposedException` or, for a value Rust checks, its
	/// moved check, met by a call that held the handle before; a dispose a running call beats
	/// throws `borrowed`, as Rust refuses a drop under a borrow, and changes nothing, so the
	/// next tries again.
	static void Race<T>(T made, Func<T, bool> call, string borrowed, string? moved)
		where T : std.RustObject
	{
		var ran = 0;
		var failed = 0;
		var callers = Enumerable.Range(0, 8).Select(_ => new Thread(() =>
		{
			while (true)
			{
				bool live;
				try
				{
					live = call(made);
				}
				catch (ObjectDisposedException)
				{
					Interlocked.Increment(ref failed);
					return;
				}
				catch (InvalidOperationException e) when (e.Message == moved)
				{
					Interlocked.Increment(ref failed);
					return;
				}
				Check(live, "a call racing a dispose reads the live value");
				Interlocked.Increment(ref ran);
			}
		})).ToList();
		callers.ForEach(t => t.Start());
		while (Volatile.Read(ref ran) < 100)
		{
			Thread.Yield();
		}
		while (true)
		{
			try
			{
				made.Dispose();
				break;
			}
			catch (InvalidOperationException e)
			{
				Check(e.Message == borrowed, $"a dispose racing a call throws: {e.Message}");
			}
		}
		callers.ForEach(t => t.Join());
		Check(failed == 8, "every call after a dispose throws");
		made.Dispose();
	}

	/// An input task named `name`, which says when Rust frees it, as `fixtures/api/examples/payloads.rs`'s
	/// `Countdown` says when it drops: Rust's free cancels its token, which runs the
	/// registration on Rust's thread, before the call it fed completes. `dropped` completes then too.
	sealed class Countdown
	{
		readonly string name;
		readonly TaskCompletionSource<bool> dropped = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);

		internal Countdown(string name) => this.name = name;

		/// The task of `body`, its token watched from its start.
		internal Func<CancellationToken, Task<T>> Of<T>(Func<CancellationToken, Task<T>> body) => token =>
		{
			token.Register(() =>
			{
				Console.WriteLine("drop " + name);
				dropped.SetResult(true);
			});
			return body(token);
		};

		/// Waits until Rust freed it, which a task Rust freed before it started reaches only
		/// once the thread pool runs it.
		internal Task Dropped() => Bounded(dropped.Task);
	}

	/// `error`, a deadline's, as the native transcript names it.
	static string Deadline(Exception error)
	{
		Check(error is api.ErrorException e && e.Error is api.Error.Overflow, "within fails only by its deadline: " + error);
		return "timeout";
	}

	/// What each function taking a future of a concrete output makes of a task C# implements
	/// of that output: each line as `fixtures/api/examples/outputs.rs` prints it natively.
	static async Task Outputs()
	{
		Console.WriteLine("widened " + await api.Lib.Widened(async _ => { await Task.Yield(); return 21u; }));
		Console.WriteLine("quoted " + await api.Lib.Quoted(_ => Task.FromResult<std.Str>("moved")));
		var home = new api.Label("home", new api.Point(1, -2), new std.Duration(1, 500_000_000));
		Console.WriteLine("located " + await api.Lib.Located(async _ => { await Task.Yield(); return home; }));
		Console.WriteLine("located " + await api.Lib.Located(_ => Task.FromResult(new api.Label("", null, null))));
		Console.WriteLine("adopted " + await api.Lib.Adopted(async _ => { await Task.Yield(); return api.Counter.New("kept", 41); }));
		Console.WriteLine("placed " + await api.Lib.Placed(async _ => { await Task.Yield(); return new api.Point(3, 4); }));
		Console.WriteLine("placed " + await api.Lib.Placed(_ => throw new api.ErrorException(new api.Error.Underflow(5))));
		foreach (var error in new api.Error?[] { null, new api.Error.Overflow() })
		{
			try
			{
				var n = await api.Lib.Verified(async _ =>
				{
					await Task.Yield();
					if (error != null)
					{
						throw new api.ErrorException(error);
					}
				});
				Console.WriteLine("verified ok " + n);
			}
			catch (api.ErrorException e)
			{
				Console.WriteLine("verified error " + e.Message);
			}
		}
		Console.WriteLine("framed " + await api.Lib.Framed(async _ => { await Task.Yield(); return new std.Bytes(new byte[] { 1, 2, 3 }); }));
		Console.WriteLine("chunked " + await api.Lib.Chunked(_ => Task.FromResult(new std.Bytes(new byte[] { 255, 0 }))));
		Console.WriteLine("spanned " + await api.Lib.Spanned(async _ => { await Task.Yield(); return new api.RangeU32(3, 7); }));
		Console.WriteLine("gauged " + await api.Lib.Gauged(async _ => { await Task.Yield(); return new api.NeedleF32(3.25f); }));
	}

	/// What `within` and its kin make of tasks C# implements: each line as
	/// `fixtures/api/examples/payloads.rs` prints it natively.
	static async Task Payloads()
	{
		// The call polls twice before any wake, its start's poll and one with its waker, and a
		// task already done may still pend in both, as the thread pool runs it: so each input
		// that ends has two pending polls to spare, where the native one may have fewer.
		var value = new Countdown("value");
		try
		{
			Console.WriteLine("value ok " + await api.Lib.Within(3, value.Of(async _ => { await Task.Yield(); return 7u; })));
		}
		catch (Exception e)
		{
			Console.WriteLine("value " + Deadline(e));
		}
		// Pending at the first poll, with no poll to spare: its free may run before it starts.
		var late = new Countdown("late");
		try
		{
			var got = await api.Lib.Within(0, late.Of(async token => { await Task.Delay(System.Threading.Timeout.Infinite, token); return 1u; }));
			await late.Dropped();
			Console.WriteLine("late ok " + got);
		}
		catch (Exception e)
		{
			await late.Dropped();
			Console.WriteLine("late " + Deadline(e));
		}
		var text = new Countdown("text");
		try
		{
			Console.WriteLine("text ok " + await api.Lib.Within(2, text.Of(async _ => { await Task.Yield(); return "moved"; })));
		}
		catch (Exception e)
		{
			Console.WriteLine("text " + Deadline(e));
		}
		var unit = new Countdown("unit");
		try
		{
			await api.Lib.Within(2, unit.Of(_ => Task.FromResult(new ValueTuple())));
			Console.WriteLine("unit ok");
		}
		catch (Exception e)
		{
			Console.WriteLine("unit " + Deadline(e));
		}
		var awaited = new Countdown("awaited");
		Console.WriteLine("awaited ok " + await api.Lib.Awaited(awaited.Of(async _ => { await Task.Yield(); return 9u; })));
		var awaitedUnit = new Countdown("awaited unit");
		await api.Lib.Awaited(awaitedUnit.Of(async _ => { await Task.Yield(); return new ValueTuple(); }));
		Console.WriteLine("awaited unit ok");
		// A binding's own task as the input, of a task C# implements.
		var nested = new Countdown("nested");
		Console.WriteLine("nested ok " + await api.Lib.Awaited(token => api.Lib.Awaited(nested.Of(async _ => { await Task.Yield(); return 4u; }), token).AsTask()));
		var sent = new Countdown("sent");
		Console.WriteLine("sent ok " + await api.Lib.AwaitedSend(sent.Of(async _ => { await Task.Yield(); return 6u; })));
		var first = new Countdown("first");
		var second = new Countdown("second");
		Console.WriteLine("both ok " + await api.Lib.Both(first.Of(async _ => { await Task.Yield(); return "dropped"; }), second.Of(_ => Task.FromResult(5u))));
		// An input that throws: its own exception, apart from the deadline's, as the native
		// input's `Err` is.
		var failed = new Countdown("failed");
		try
		{
			Console.WriteLine("failed ok " + await api.Lib.Within(3, failed.Of<uint>(async _ => { await Task.Yield(); throw new InvalidOperationException("boom"); })));
		}
		catch (api.ErrorException e)
		{
			Console.WriteLine("failed " + Deadline(e));
		}
		catch (InvalidOperationException e)
		{
			Console.WriteLine("failed error " + e.Message);
		}
		var got_ = new Countdown("got");
		try
		{
			Console.WriteLine("got ok " + await api.Lib.Within(3, got_.Of<uint>(_ => throw new InvalidOperationException("boom"))));
		}
		catch (api.ErrorException e)
		{
			Console.WriteLine("got " + Deadline(e));
		}
		catch (InvalidOperationException e)
		{
			Console.WriteLine("got error " + e.Message);
		}
		// A cancelled input stays cancelled, with its own exception, ready at the first poll or not.
		var cancelled = new OperationCanceledException("input");
		var call = api.Lib.Within<uint>(1000, async _ => { await Task.CompletedTask; throw cancelled; }).AsTask();
		try
		{
			await call;
			Check(false, "a cancelled input completes");
		}
		catch (OperationCanceledException e)
		{
			Check(ReferenceEquals(e, cancelled), "a cancelled input's own exception comes back");
		}
		Check(call.IsCanceled, "a cancelled input's call is cancelled");
		// A task faulted, not cancelled, with an `OperationCanceledException` is cancelled
		// too, as the pending path reports it, which `Task.Run` above may take instead.
		var faulted = new OperationCanceledException("faulted");
		var ready = ReadyPayload(Task.FromException<uint>(faulted));
		try
		{
			await ready;
			Check(false, "a faulted input completes");
		}
		catch (OperationCanceledException e)
		{
			Check(ReferenceEquals(e, faulted), "a faulted input's own exception comes back");
		}
		Check(ready.IsCanceled, "an input faulted with a cancellation is cancelled at the first poll");
	}

	/// What a call returns when Rust finds its input `task` done at the first poll.
	static unsafe Task<uint> ReadyPayload(Task<uint> task) =>
		std.Ffi.Payload<uint>(new std.Ffi.CPayload { data = std.Ffi.Give(task), tag = std.Ffi.PayloadTag }).AsTask();

	/// Futures: a cancel frees the Rust future and loses nothing, and a wake during a poll
	/// polls again.
	static async Task Futures()
	{
		using var channel = api.Channel.New();
		using (var cancel = new CancellationTokenSource())
		{
			var recv = channel.Recv(cancel.Token);
			Check(!recv.IsCompleted, "a recv pends on an empty channel");
			cancel.Cancel();
			try
			{
				await recv;
				Check(false, "a cancelled recv throws");
			}
			catch (OperationCanceledException)
			{
			}
		}
		channel.Send(Utf8("after cancel"));
		Check(_Text(await channel.Recv()) == "after cancel", "a cancelled recv loses nothing");
		// A future whose error is an object: the handle its poll wrote, whose kind reads where
		// it was caught and which Rust then takes back by value, disposing it.
		Check(await Bounded(api.Lib.FoundLater(4).AsTask()) == 8, "a fallible future returns Ok");
		try
		{
			await Bounded(api.Lib.FoundLater(0).AsTask());
			Check(false, "a future fails with an object");
		}
		catch (api.IoErrorException e)
		{
			var missing = e.Error;
			try
			{
				api.Lib.AttemptIo(0, "", false);
				Check(false, "attempt_io fails");
			}
			catch (api.IoErrorException sync)
			{
				using (sync.Error)
				{
					Check(missing.Kind() == sync.Error.Kind() && missing.Kind().Debug() == "NotFound", "a future's object error reads its kind");
				}
			}
			Check(api.Lib.FailureKind(missing).ToString() == "NotFound", "a future's object error goes back to Rust");
			Check(missing.IsClosed, "a future's object error moved back is disposed");
		}
		var start = api.Moment.New(0, 1000) ?? throw _None();
		// A cancel from another thread stops a future that wakes itself in every poll, which
		// polls again at once on the thread that made it.
		using (var cancel = new CancellationTokenSource())
		{
			var spins = 0;
			var spinning = api.Lib.Drive(
				start,
				(now, waiter) =>
				{
					if (Interlocked.Increment(ref spins) == 100)
					{
						ThreadPool.QueueUserWorkItem(_ => cancel.Cancel());
					}
					using (var waker = waiter.Waker())
					{
						waker.Wake();
					}
					return null;
				},
				cancel.Token
			);
			try
			{
				await Bounded(spinning.AsTask());
				Check(false, "a future that wakes itself throws once cancelled");
			}
			catch (OperationCanceledException)
			{
			}
		}
		// On a context of one thread, as a UI's, a future that wakes itself in every poll polls
		// again on a later turn of it, so the call returns and work posted to it runs between.
		{
			var loop = new Loop();
			Task? spun = null;
			var polls = 0;
			var thread = new Thread(() => loop.Run(() =>
			{
				var cancel = new CancellationTokenSource();
				spun = api.Lib.Drive(
					start,
					(now, waiter) =>
					{
						polls++;
						using (var waker = waiter.Waker())
						{
							waker.Wake();
						}
						return null;
					},
					cancel.Token
				).AsTask();
				loop.Post(_ => cancel.Cancel(), null);
			}));
			thread.Start();
			Check(thread.Join(TimeSpan.FromSeconds(10)), "a future that wakes itself yields to its context");
			Until(() => spun!.IsCompleted, "a future that wakes itself ends once cancelled on its context");
			Check(spun!.IsCanceled && polls >= 2, "work posted to its context cancels a future that wakes itself");
		}
		// A cancel from inside a poll, on the thread polling, frees the future only once Rust's
		// poll returns.
		using (var cancel = new CancellationTokenSource())
		{
			std.Waker? kept = null;
			var polls = 0;
			var cancelling = api.Lib.Drive(
				start,
				(now, waiter) =>
				{
					switch (++polls)
					{
						case 1:
							break;
						case 2:
							kept = waiter.Waker();
							break;
						default:
							cancel.Cancel();
							break;
					}
					return null;
				},
				cancel.Token
			);
			kept!.Wake();
			try
			{
				await Bounded(cancelling.AsTask());
				Check(false, "a future cancelled in its poll throws");
			}
			catch (OperationCanceledException)
			{
			}
			Check(polls == 3, "a future cancelled in its poll polls no more");
			kept.Wake();
			kept.Dispose();
		}
		// A token cancelled before the call cancels a future that pends, and not one ready at once.
		using (var cancelled = new CancellationTokenSource())
		{
			cancelled.Cancel();
			channel.Send(Utf8("ready"));
			Check(_Text(await channel.Recv(cancelled.Token)) == "ready", "a ready recv ignores its token");
			var pending = channel.Recv(cancelled.Token);
			try
			{
				await pending;
				Check(false, "a recv of a cancelled token throws");
			}
			catch (OperationCanceledException)
			{
			}
			channel.Send(Utf8("kept"));
			Check(_Text(await channel.Recv()) == "kept", "a recv of a cancelled token takes nothing");
		}
		// A dispose of a handle a pending call borrows throws, as Rust refuses a drop under a
		// borrow, and changes nothing: the call ends as it would, and then the dispose passes.
		{
			var other = api.Channel.New();
			var held = other.Recv();
			var sender = other.Clone();
			Throws<InvalidOperationException>(other.Dispose, "a dispose under a pending call throws", e => e.Message == "Channel.Dispose: a handle is already borrowed by an unfinished future of Channel.Recv");
			sender.Send(Utf8("held"));
			Check(_Text(await held) == "held", "the pending call ends as it would");
			other.Dispose();
			Throws<ObjectDisposedException>(other.Clear, "a call after a dispose throws");
			sender.Dispose();
		}
		// A send from another thread wakes the recv pending here, each time, racing its poll.
		for (var k = 0; k < 200; k++)
		{
			var recv = channel.Recv();
			var text = k.ToString();
			await Task.Run(() => channel.Send(Utf8(text)));
			Check(_Text(await Bounded(recv.AsTask())) == text, "a send from another thread wakes the recv");
		}
	}

	[DllImport("libc", EntryPoint = "prctl")]
	static extern int Prctl(int option, ulong a, ulong b, ulong c, ulong d);

	/// Each broken contract, which fails loud.
	static void Fail(string which)
	{
		if (RuntimeInformation.IsOSPlatform(OSPlatform.Linux))
		{
			// Non-dumpable, an expected abort writes no core. PR_SET_DUMPABLE is 4.
			Check(Prctl(4, 0, 0, 0, 0) == 0, "prctl");
		}
		switch (which)
		{
			case "moved":
			{
				var c = api.Counter.New("c", 0);
				c.IntoLabel(null);
				c.Get();
				break;
			}
			case "outlived":
			{
				var meters = api.Meters.New();
				var first = meters.First();
				meters.Clear();
				first.Count();
				break;
			}
			case "lent moved":
				api.Registry.New(api.Counter.New("c", 0)).Edit(counter =>
				{
					counter.IntoLabel(null);
					return false;
				});
				break;
			case "lent kept":
			{
				api.Counter? kept = null;
				api.Registry.New(api.Counter.New("c", 0)).Edit(counter =>
				{
					kept = counter;
					return false;
				});
				kept!.Get();
				break;
			}
			case "callback threw":
				api.Lib.Emit(new CountLog(() => throw new InvalidOperationException("a log failed")), new byte[] { 1 });
				break;
			// Only the exception of Rust's error fails a closure.
			case "closure threw":
				_Block(api.Lib.Drive(api.Moment.New(0, 1000)!.Value, (_, _) => throw new InvalidOperationException("a poll failed")));
				break;
			// Only an IOException fails a reader.
			case "reader threw":
				api.Lib.Tail(new Thrower(), 1);
				break;
			default:
				Check(false, "no case " + which);
				break;
		}
	}
}
