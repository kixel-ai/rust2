-- The same after the signature edit, over 7 hops.
import MoqNet

def main : IO Unit :=
  IO.println (moq_net.route.relay.debounce { secs := 1, nanos := 0 } 7).secs
