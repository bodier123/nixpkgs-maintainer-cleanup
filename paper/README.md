# Syntax-Aware Maintainer Removal in Nixpkgs

ITC 492 Senior Design, December 13, 2026. The main file is
[paper.tex](paper.tex). It loads the six [chapters](chapters/) in reading order
and uses [references.bib](references.bib). All figures are drawn in LaTeX.

## Build

With GNU Make, latexmk, pdfLaTeX, TikZ, biblatex, and Biber installed, run
the following from the repository root.

```sh
make paper
```

The output is `paper/paper.pdf`. To remove intermediate files and keep the PDF,
run `latexmk -cd -c paper/paper.tex`. The repository includes the submitted PDF.
Rebuilding replaces that file locally and may change its checksum.

## Evidence

The [first experiment](../docs/EVALUATION.md) used the checkout editor at
`2f989d3`. The [five-PR comparison](../docs/PACKAGE-COVERAGE.md) records the
December 9 runs, upstream revisions, and Nix evaluation procedure. The results
chapter derives the paired counts and chart from the
[67 labeled memberships](../docs/package-coverage.tsv). To recount the
transitions and per-PR totals from the repository root, run

```sh
awk -F '\t' 'NR > 1 {print $6 " -> " $7}' docs/package-coverage.tsv | sort | uniq -c
awk -F '\t' 'NR > 1 {print $1, $7}' docs/package-coverage.tsv | sort | uniq -c
```

The December 12 checks repeated the project fixture and the full five-PR
comparison, including the byte and Nix metadata checks in Section 4.5.
