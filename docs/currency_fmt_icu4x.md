# ICU4X currency formatter and the CLDR currency test data

*Draft, written by AI from a local run on 2026-12-10. Not yet reviewed.*

The ICU4X currency formatter matches 24,388 of the 27,138 rows of the CLDR currency test data (89.87%). 2,750 rows differ. No row gives an error, and none is unsupported.

ICU4X 2.4.0 and ICU4X `main` (`cb3017dc17`) give the same output on every row.

## What was run

- **Data**: the 10 TSV files at the head of [cldr#6302](https://github.com/unicode-org/cldr/pull/6302) (`73ca395f0d`), copied to [testgen/icu79/currency](../testgen/icu79/currency). 27,138 rows, 106 locales, 153 currencies. The expected values come from ICU4J 79.1.
- **ICU4X**: release 2.4.0 from crates.io, and `main` at `cb3017dc17`. Both carry CLDR 49.0.0 data.
- **Pipeline**: the test generator, the test driver and the verifier of this repository, with a new test type `currency_fmt`.
- **CLDR data for the causes**: CLDR 49, from the `release-49` tag and the 49.0.0 JSON. Some patterns in the `release-49` XML are provisional or unconfirmed, and they are not in the JSON.

## Results by format

| Format | Rows | Match | Differ |
| :--- | ---: | ---: | ---: |
| Standard and accounting (symbol, narrow symbol, code, name) | 18,646 | 18,289 (98.1%) | 357 |
| Compact (`short`) | 7,992 | 5,914 (74.0%) | 2,078 |
| `noCurrency` | 500 | 185 (37.0%) | 315 |
| **Total** | **27,138** | **24,388 (89.87%)** | **2,750** |

## Why rows differ

Every differing row is assigned to one cause.

| Rows | Cause | Checked against |
| ---: | :--- | :--- |
| 1,187 | Compact: ICU4X rounds to the currency's fraction digits before it compacts | ICU4X code |
| 827 | Compact: ICU4X does not use CLDR's compact currency patterns | ICU4X code, CLDR patterns |
| 315 | `noCurrency`: ICU4X uses CLDR's `noCurrency` pattern, ICU4J does not | CLDR 49 JSON, all 500 rows |
| 168 | Ties: ICU4J rounds half-even, ICU4X half-expand | ICU4X code |
| 154 | Symbol: CLDR has the ISO code as the symbol, ICU4X shows a parent's symbol | CLDR 49 data |
| 49 | Name: the locale's `unitPattern` is not used | ICU4X code, CLDR patterns |
| 46 | No-break space after a symbol that ends with a dot | Not checked |
| 3 | `tr` TRY accounting: per-currency `<pattern>` | CLDR data, ICU4X code |
| 1 | `sr-Latn` XAF name: plural form | Not investigated |

### One example per cause

A string with invisible characters is shown as it is, then with escapes.

| Cause | Case | Expected (ICU4J) | ICU4X |
| :--- | :--- | :--- | :--- |
| Compact rounding | `en` USD 0.00831765 | `$0.0083` | `$0.01` |
| Compact rounding | `bs` ALL 1.2 | `1,2 ALL`, `1,2\u{00A0}ALL` | `1 ALL`, `1\u{00A0}ALL` |
| Compact patterns | `ar` USD -1230.05 | `‎-‏1.2 ألف US$`, `\u{200E}-\u{200F}1.2\u{00A0}ألف\u{00A0}US$` | `‏‎-1.2 ألف US$`, `\u{200F}\u{200E}-1.2\u{00A0}ألف\u{00A0}US$` |
| Compact patterns | `fy` USD -1230.05 | `-US$ 1,2K`, `-US$\u{00A0}1,2K` | `US$ 1,2K-`, `US$\u{00A0}1,2K-` |
| `noCurrency` | `de` USD 0.0 | `0,00 `, `0,00\u{00A0}` | `0,00` |
| Ties | `en` USD -0.125 | `-$0.12` | `-$0.13` |
| Symbol | `de-CH` EUR 0.0 | `EUR 0.00`, `EUR\u{00A0}0.00` | `€ 0.00`, `€\u{00A0}0.00` |
| Name | `ja` USD 0.0 | `0.00米ドル` | `0.00 米ドル` |
| Dot symbol | `en` CHF 1.2, narrow symbol | `Fr. 1.20`, `Fr.\u{00A0}1.20` | `Fr.1.20` |
| `tr` TRY | `tr` TRY -1230.05, accounting | `-₺1.230,05` | `(₺1.230,05)` |
| Plural | `sr-Latn` XAF 1.2, name | `1 centralnoafrički franak` | `1 centralnoafričkih franaka` |

### Notes on the causes

- **Compact rounding (1,187)**. ICU4X applies the currency precision first, then compacts. ICU4J applies compact rounding. 706 rows have an input below 1. The other 481 are `1.2` with a zero-digit currency.
- **Compact patterns (827)**. ICU4X combines the decimal compact pattern with the standard currency pattern. ICU4J uses the short `currencyFormats` patterns. In 778 of these rows, CLDR 49's short currency pattern disagrees with the same locale's standard currency pattern or decimal compact pattern:
  - The short pattern has no negative form and the standard pattern has one (`ar`, `he`, `fy`, `nl`, `lo`): 726. For `ar`, ICU4J puts the sign before the RLM, and ICU4X puts it after, as the standard pattern does.
  - The currency suffix is not localized and the decimal one is (`fy`, `ps`): 24
  - The symbol is on the other side of the number (`sd`, `mn`): 18
  - Spacing between the symbol and the number differs (`ha`, `fa`, `ta`): 10

  The other 49 rows:
  - `bn`, `km`, `si` (43): the short pattern has a plain form and an `alt="alphaNextToNumber"` form with a space. In these patterns the symbol stands next to the compact suffix, not next to the number. ICU4J uses the plain form, and the ICU4X result equals the alt form.
  - `sw` (6): the compact patterns have a negative form that ICU4X does not use.

  [compact_currency_patterns.md](compact_currency_patterns.md) checks this difference in all CLDR 49 locales.
- **`noCurrency` (315)**. In all 500 `noCurrency` rows, the text around the number in the ICU4X result is what CLDR 49's `noCurrency` pattern gives. In the 315 differing rows, the ICU4J value is not. ICU4J takes the symbol out of the standard pattern instead:
  - 260 rows keep the no-break space that stood next to the symbol.
  - 50 `ar-EG` rows also keep the RLM of the standard pattern. The `noCurrency` pattern for `arab` digits is `#,##0.00`.
  - 5 `fy` accounting negatives keep the parentheses. The accounting `noCurrency` pattern of `fy` is `#,##0.00;#,##0.00-`.
- **Ties (168)**. Inputs 0.125 and 0.005 with a two-digit currency, in `en`, `ar` and `de`.
- **Symbol (154)**. In CLDR 49 the symbol of these locale and currency pairs is the ISO code itself. ICU4J shows the ISO code. ICU4X shows the symbol of a parent locale. The open ICU4X PR [#8652](https://github.com/unicode-org/icu4x/pull/8652) is about this case. It was not tested in this run. 7 of the rows also have the compact rounding difference.
  - `<symbol>` is the ISO code: 97 rows (`de_CH` EUR, `es_419` EUR and USD, `pl` GBP and others)
  - `<symbol alt="narrow">` is the ISO code: 51 rows (`bg` UAH, `fi` HUF, `sq` KRW and others)
  - `<symbol>` is the ISO code and there is no narrow symbol: 6 rows (`fr_CA` XPF)
- **Name (49)**. On `main`, the name constructors load the pattern with a default request, so every locale gets root's `{0} {1}`. `ja` and `zh` get a space they should not have, `fr-CA` a plain space, and `si` the wrong order.
- **Dot symbol (46)**. `Fr.`, `Cg.` and `රු.` get a no-break space in ICU4J and none in ICU4X. ICU4X uses the spaced pattern only when the symbol's character next to the number is a letter, and a dot is not a letter. Which one TR35 asks for was not checked in this run.
- **`tr` TRY (3)**. CLDR `tr` has `<pattern>¤#,##0.00</pattern>` for TRY. ICU4J uses it for accounting too, so the parentheses are gone. ICU4X's data generation does not read per-currency patterns.

## Found on the way

- **The data cannot tell 2.4.0 from `main`.** It has no `fr_CH`, `de_AT`, `kea` or `pt_CV` rows, and no PTE rows. So the fixes in ICU4X #8773, #8775 and #8489 are never reached. A probe outside the data confirms that the two builds differ there:

  | Probe | 2.4.0 | `main` |
  | :--- | :--- | :--- |
  | `fr-CH` CHF 12345.67 | `12'345,67 CHF`, `12'345,67\u{00A0}CHF` | `12'345.67 CHF`, `12'345.67\u{00A0}CHF` |
  | `de-AT` EUR 12345.67 | `€ 12 345,67`, `€\u{00A0}12\u{00A0}345,67` | `€ 12.345,67`, `€\u{00A0}12.345,67` |
  | `pt-PT` PTE 1300, compact | `1,3 mil`, `1,3\u{00A0}mil` | `1,3 mil PTE`, `1,3\u{00A0}mil\u{00A0}PTE` |

- **The test driver loses one test per full batch.** With the usual `--per_execution 10000`, 2 of the 27,138 tests got no result. The run used `100000`. The cause is in `run_all_single_tests` in [testplan.py](../testdriver/testplan.py): the test that triggers a flush is not added to the next batch. It is not changed here.

## What this change adds

- Data and generator: [testgen/icu79/currency](../testgen/icu79/currency), [currency_fmt.py](../testgen/generators/currency_fmt.py)
- ICU4X executor code: [currencyfmt.rs](../executors/rust/src/currencyfmt.rs)
- Executors: [executors/rust/2.4](../executors/rust/2.4) (crates.io) and [executors/rust/main](../executors/rust/main) (pinned to `cb3017dc17`)
- Schemas: [schema/currency_fmt](../schema/currency_fmt)
- Small edits that register the test type and let the shared Rust code build with ICU4X 2.4

## Not done

- `currency_fmt` is not in `run_config.json`, and the new executors are not in the `run-rust.yml` matrix. So CI and `generateDataAndRun.sh` do not run it yet.
- ICU4X 2.4 needs Rust 1.88. The scripts and CI pin 1.87. The run used 1.98.0.
- Only the ICU4X executor has `currency_fmt`.
- After the changes to the shared Rust code, only the 2.2, 2.4 and `main` executors were built. Clippy was not run.

Checks that were run: the schemas are valid, the generated data and the test output match them, and `rustfmt --check` is clean on the changed Rust files.

## How to rerun

<details>
<summary>Commands</summary>

```bash
# In testgen/
python3 testdata_gen.py --icu_versions icu79 --test_types currency_fmt
# In the repository root
mkdir -p TEMP_DATA/testData TEMP_DATA/testOutput TEMP_DATA/testReports
cp -r testgen/icu79 TEMP_DATA/testData/
# Build one executor (2.4 or main). Needs Rust 1.88 or later.
cargo build --release --manifest-path executors/rust/2.4/Cargo.toml --target-dir executors/rust/target
# In testdriver/
python3 testdriver.py --icu_version icu79 --output_name icu79@icu4x_2_4 --exec rust \
  --test_type currency_fmt --file_base ../TEMP_DATA --per_execution 100000 --ignore null
# In verifier/. The dashboard is TEMP_DATA/testReports/index.html.
python3 verifier.py --file_base ../TEMP_DATA --exec rust --test_type currency_fmt --platform_order ICU4X
```

</details>
