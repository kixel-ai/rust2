-- Prints moq-net's translated debounce of one second, in seconds.
import MoqNet

def main : IO Unit :=
  IO.println (moq_net.route.relay.debounce { secs := 1, nanos := 0 }).secs
