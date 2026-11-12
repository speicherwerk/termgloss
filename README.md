# TermGloss

This software and everything else in this repository is fully human-made. No LLM
was used for any of it.

-----

TermGloss is a simple Rust program that collects all
[`/-terms`](https://typst.app/docs/reference/model/terms/) from a given set of
typst documents into an alphabetically sorted glossary in a separate file.

## Usage

Install via cargo:

```bash
cargo install --git https://www.github.com/speicherwerk/termgloss
```

And then use as follows:

```bash
Usage: termgloss [OPTIONS] --output <OUTPUT> <INPUTS>...

Arguments:
  <INPUTS>...  Where to find the /-terms

Options:
  -o, --output <OUTPUT>  Where to write the glossary to. NOTE: This file will get created or truncated (all previous contents deleted)!
  -e, --error-on-dup     Exit with an error before writing anything if a duplicate term was found. Default: Shows a warning but continues, putting only the last definition of every term in the glossary
      --split-at-commas  If a term contains a comma, also split it at the (first) comma and put the term in reverse order without the comma into the glossary with a link to the original entry
      --confer <CONFER>  Alternative text for "Cf." when `split-at-commas` is on [default: Cf.]
  -h, --help             Print help
  -V, --version          Print version
```

## Features

Beyond collecting terms and outputting them alphabetically ordered, `termgloss`
has the following features:

* `error-on-dup`: Exit with an error when a duplicate term is found
* `split-at-commas`: When a term contains at least one comma, also split it at
   the first comma and add them in reverse order and without the comma into the
   glossary with a confer-link.  
   Example: `Einstein, Albert: Swiss scientist` would spawn two glossary entries:  
   `Einstein, Albert<glossterm1>: Swiss scientist` and  
   `Albert Einstein: Cf. #link(<glossterm1>, [_Einstein, Albert_])`  
   The text used for »`Cf.`« can be customized.  
   This naive approach works well for names and produces satisfying albeit not
   perfect results for most other scenarios

## Recommended Workflow

Have a `Makefile` build the glossary before your main document and `#include`
the glossary, for example:

```Makefile
index.pdf: index.typ
    termgloss -o glossary.typ index.typ
    typst compile index.typ
```
