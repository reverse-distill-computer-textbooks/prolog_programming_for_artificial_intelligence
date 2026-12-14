# Prolog Programming for Artificial Intelligence (1986)

Original study notes for Ivan Bratko, Addison-Wesley, 1986 first edition, ISBN 0-201-14224-4. See the [chapter index](CHAPTERS.md) and the [first-edition scan](https://studylib.net/doc/25863161/prolog---ivan-brakto). The chapter outline is edition-specific. Historical rule systems are studied in benign, synthetic domains.

Run `python3 -m http.server 8000` from the repository root and visit http://localhost:8000 for the searchable reader. It uses CDN Markdown and highlighting assets. The repository is private and has no public Pages deployment.

## Run and test the labs

```sh
for lab in avl reduction; do
  python3 examples/python/$lab.py
  python3 examples/python/$lab.py --test
  rustc --edition 2021 examples/rust/$lab.rs -o /tmp/bratko-$lab
  /tmp/bratko-$lab
  rustc --edition 2021 --test examples/rust/$lab.rs -o /tmp/bratko-$lab-test
  /tmp/bratko-$lab-test
done
```

The [license](LICENSE) applies only to the original notes, examples, and diagram here.
