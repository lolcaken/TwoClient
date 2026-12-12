# Benchmarks

Protocol: `docs/BENCHMARKS.md` (runs A–D, warmup, paired runs, frame-time definitions).

- `measure-launcher.ps1` — launcher startup-window latency + settled idle
  CPU/private-bytes sampling on Windows. Gameplay FPS is never inferred from
  launcher numbers.
- `results/` — sanitized raw JSON outputs. Every file records host, exe hash,
  label and timestamp. Results from the Core Ultra 5 225U / 16 GB development
  host must stay labeled as such; target-laptop (i5-8265U / UHD 620 / 8 GB)
  results are pending a run on that machine.

One dev-host launcher smoke result exists
(`results/launcher-devhost-thin-20261213-032459.json`: window-ready 893 ms,
settled idle ~98 MB private / 0% CPU over 30 s, Core Ultra 5 225U host,
thin-LTO build). It is **not** a target-laptop result and says nothing
about gameplay FPS. Numbers are published only with the exact scenario
(instance copy, world, camera path, settings, mods, Java) that produced
them.
