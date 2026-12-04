-- Prints moq-net's translated debounce of one second, in seconds.
import MoqNet
import Kio

def main : IO Unit :=
  let zero : kio.clock.instant.Instant := ⟨0⟩
  IO.println s!"{(moq_net.route.relay.debounce { secs := 1, nanos := 0 }).secs} {(zero.duration_since zero).secs}"
