# Sibilla E quick start

Run from the extracted archive directory on Linux x86-64 GNU. Use a dedicated VM or container for untrusted samples.

```sh
./sibilla-e --help
./sibilla-e extract corpus --files ./samples --type unknown -o ./base
./sibilla-e extract pdf -i ./sample.pdf --type unknown -o ./features.parquet
./sibilla-e inspect ./features.parquet --json
```

Use a new output path for each run. Choose `benign` or `malicious` for a collection with a known label. Transfer the complete base directory to [Sibilla B](https://github.com/younidev-org/sibilla-dataset-builder) for dataset assembly. For standalone PDF tables, include the hidden configuration sidecar.

See the [extractor guide](https://github.com/younidev-org/sibilla-extractor#quick-start) and the bundled `LICENSE.txt`.
