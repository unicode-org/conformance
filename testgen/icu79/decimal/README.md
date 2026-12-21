# CLDR decimal test data

Copies of the TSV files in `common/testData/decimal` of the CLDR repository,
taken from the `release-49` tag (commit
`96e54b273d2da4ec6fbad350ba19ff23fa24a588`). The files are the same on CLDR
`main` as of 2026-12-11. The expected values in these files come from ICU4J
79.1 (CLDR-19820, https://github.com/unicode-org/cldr/pull/6173).

`testgen/generators/cldr_decimal_fmt.py` turns them into the
`cldr_decimal_fmt` tests.
