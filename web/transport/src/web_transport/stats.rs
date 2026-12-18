use std::time::Duration;

use rust2_web_host::JsHandle;

use super::host;

/// What the browser reports of a session's connection, as `getStats()`'s
/// `WebTransportConnectionStats` does: each field it reports, and none of those it does not.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Stats {
	/// Bytes sent, retransmissions included.
	pub bytes_sent: Option<u64>,
	/// Bytes received.
	pub bytes_received: Option<u64>,
	/// Bytes sent and found lost.
	pub bytes_lost: Option<u64>,
	/// Packets sent.
	pub packets_sent: Option<u64>,
	/// Packets received.
	pub packets_received: Option<u64>,
	/// Packets sent and found lost.
	pub packets_lost: Option<u64>,
	/// The smoothed round-trip time.
	pub smoothed_rtt: Option<Duration>,
	/// The round-trip time's variation.
	pub rtt_variation: Option<Duration>,
	/// The least round-trip time seen.
	pub min_rtt: Option<Duration>,
	/// The rate the browser estimates the connection sends at, in bits per second.
	pub estimated_send_rate: Option<u64>,
}

/// The fields of `stats`, a `WebTransportConnectionStats`.
pub(crate) fn read(stats: &JsHandle) -> Stats {
	let mut out = host::StatsOut {
		present: 0,
		values: [0.0; host::STATS],
	};
	// SAFETY: the handle keeps its token live across the call, and `out` outlives it.
	unsafe { host::webtransport_stats_read(stats.as_ref(), &mut out) };
	// The `i`th field in host.ts's order, a number JavaScript reported.
	let field = |i: u32| {
		let present = out.present.checked_shr(i).is_some_and(|bits| bits & 1 != 0);
		present.then(|| out.values.get(i as usize).copied()).flatten()
	};
	// A count, which a browser reports as a whole number.
	let count = |i| field(i).map(|n| n as u64);
	// A time in milliseconds.
	let time = |i| field(i).and_then(|ms| Duration::try_from_secs_f64(ms / 1000.0).ok());
	Stats {
		bytes_sent: count(0),
		bytes_received: count(1),
		bytes_lost: count(2),
		packets_sent: count(3),
		packets_received: count(4),
		packets_lost: count(5),
		smoothed_rtt: time(6),
		rtt_variation: time(7),
		min_rtt: time(8),
		estimated_send_rate: count(9),
	}
}
