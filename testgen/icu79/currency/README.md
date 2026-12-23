# CLDR currency test data

Copies of the TSV files in `common/testData/currency` of the CLDR repository,
taken from https://github.com/unicode-org/cldr/pull/6302 at commit
`73ca395f0dd94f7255f20967717c7db15eb99cbb`. The expected values in these files
come from ICU4J 79.1.

`testgen/generators/currency_fmt.py` turns them into the `currency_fmt` tests.
