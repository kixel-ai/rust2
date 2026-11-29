# rs.* spike prototype

The prototype behind [rs.md](../rs.md), kept for one commit so its numbers reproduce.
`moq.patch` adds `moq_net::spike` to moq `1aa86d5e6`; the bench programs in this commit
time its cases beside their own.

```bash
git -C ffi/.work/moq apply ../../../bench/ffi/rs-spike/moq.patch  # after just ffi moq-pin
nix develop .#bench --command just ffi bench-build "$PWD/ffi/.work/moq"
nix develop .#bench --command just ffi rn-bench
cp bench/ffi/rs-spike/run.sh bench/ffi/rs-spike/report.py ffi/target/spike/
(cd ffi && nix develop ..#bench --command target/spike/run.sh 3)
python3 bench/ffi/rs-spike/report.py ffi/target/spike/raw.tsv cpu  # or wall
nix develop .#bench --command just ffi count run --out "$PWD/ffi/target/spike/metrics.json"
python3 bench/ffi/rs-spike/counts.py ffi/target/spike/metrics.json
```
