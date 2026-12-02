-- The same after the signature edit, over 7 hops.
import MoqNet
import Kio

def main : IO Unit :=
  let zero : kio.clock.instant.Instant := ⟨0⟩
  IO.println s!"{(moq_net.route.relay.debounce { secs := 1, nanos := 0 } 7).secs} {(zero.duration_since zero).secs}"
