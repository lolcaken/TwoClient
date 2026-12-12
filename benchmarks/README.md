# Benchmarks

Protocol: `docs/BENCHMARKS.md` (runs A–D, warmup, paired runs, frame-time definitions).

- `measure-launcher.ps1` — launcher startup-window latency + settled idle
  CPU/private-bytes sampling on Windows. Gameplay FPS is never inferred from
  launcher numbers.
- `results/` — sanitized raw JSON outputs. Every file records host, exe hash,
  label and timestamp. Results from the Core Ultra 5 225U / 16 GB development
  host must stay labeled as such; target-laptop (i5-8265U / UHD 620 / 8 GB)
  results are pending a run on that machine.

No benchmark results exist yet. Numbers are published only with the exact
scenario (instance copy, world, camera path, settings, mods, Java) that
produced them.
