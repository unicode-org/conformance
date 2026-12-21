# Compact currency: the pattern ICU4X builds and the pattern CLDR ships

*Draft, written by AI from a local run on 2026-12-10. Not yet reviewed.*

ICU4X formats a compact currency amount in two steps. It formats the number with the compact decimal pattern, then puts the result into the standard currency pattern. In CLDR 49 this gives exactly CLDR's own compact currency pattern in 469 of 657 locales for positive amounts, and in 445 when negative amounts count too. Each locale is taken with its default numbering system. Over every numbering system the CLDR JSON has, it is 567 of 778 combinations of locale and numbering system.

In the other locales, the compact currency pattern is in most cases the item that is missing or was not updated. The compact decimal is the odd item in about a dozen locales, listed under cases G and H below.

This follows up on the 827 "compact patterns" rows of [currency_fmt_icu4x.md](currency_fmt_icu4x.md).

## The three CLDR items

| CLDR item | In `en` | Used for a compact currency amount by |
| :--- | :--- | :--- |
| Standard currency pattern | `¤#,##0.00` | ICU4X |
| Compact decimal pattern | `0K` | ICU4X |
| Compact currency pattern | `¤0K` | ICU4J |

Below, the **built pattern** is the standard currency pattern with the compact decimal pattern in place of the number. In `en` it is `¤0K`, the same as CLDR's compact currency pattern.

TR35 describes formatting from the compact currency pattern ([Compact Number Formats](https://www.unicode.org/reports/tr35/tr35-numbers.html#Compact_Number_Formats)). CLDR builds that pattern the same way as ICU4X: its tool `GenerateDerivedMain` puts the compact decimal pattern into the currency pattern ([CLDR-18840](https://unicode-org.atlassian.net/browse/CLDR-18840), August 2025). [CLDR-19112](https://unicode-org.atlassian.net/browse/CLDR-19112), accepted for CLDR 50, is to mark compact currency as constructed data, test that the data matches, and put the construction in the spec.

## Short answer

- **The `0` pattern is not a cause.** `0` means "no compact form for this magnitude". 73 pattern pairs in 21 locales have it, always in both the compact decimal and the compact currency pattern. In `de`, 1,200 EUR is `1200 €` (`1200\u{00A0}€`) in both libraries.
- **ICU4X's plain compact numbers match ICU4J's.** They are the same in all 527 locales checked. The one exception is negative thousands in `sw`.
- **CLDR mostly ships the built pattern.** 12,392 of 15,226 pattern pairs are equal (81.4%). 188 locales have a pair that differs.
- **Where they differ, the compact currency pattern is usually the inherited item.** In 160 of the 188 locales it is root's `¤ 0K` (`¤\u{00A0}0K`) or a parent language's pattern. The standard pattern or the compact decimal is the locale's own.
- **92 locales differ only because their own compact patterns are provisional or unconfirmed.** CLDR JSON and ICU do not ship such data. With it, every pair in these locales is equal. CLDR first added these patterns itself in 2015, as constructed data marked provisional ([CLDR-5390](https://unicode-org.atlassian.net/browse/CLDR-5390)), in 69 of the 71 locale files.
- **Most differences are about the symbol and the sign, not the compact text.** 175 locales differ in the side of the symbol or the spacing next to it, and 30 in the negative form. The compact decimal has no say in either. 28 locales differ in the compact text.

So the data supports building the pattern. It does not show the compact decimal as the main cause.

## What was compared

- **Data**: CLDR 49.0.0 JSON, the data ICU4X reads. 657 locales, each with its default numbering system. Magnitudes 10^3 to 10^14, every plural form: 15,299 pattern pairs.
- **Test**: is CLDR's compact currency pattern equal to the built pattern? Positive form, with a currency symbol. The negative form has its own section.
- **Counting**: a locale is equal only when every pattern pair is equal. One pair that differs makes it differ: `gl` and `he` differ in a single pair.
- **Source of each pattern**: the CLDR XML at `release-49`, read with inheritance and draft status. It gives the same value as the JSON for all 657 standard patterns and all 30,598 compact patterns.
- **Libraries**: ICU4X `main` (`cb3017dc17`) and ICU4J 79.1, both with CLDR 49.
- **ICU4X's locales**: ICU4X's compiled data is built for the locales with CLDR coverage basic or higher, 542 of the 657.
- **CLDR 50**: CLDR `main` (`35c3aa341c`, 2026-12-09) has the same 1,148 files in `common/main` as `release-49`, and the same `common/supplemental`. So every number here holds for CLDR 50 as it is now.

## Where the patterns differ

A pair can differ in two parts:

- **Currency part**: the side of the symbol, and the spacing or direction marks next to it. The standard pattern sets it.
- **Compact part**: the text for the magnitude and the spacing next to it. The compact decimal sets it.

| | Pattern pairs | Locales | In ICU4X's data |
| :--- | ---: | ---: | ---: |
| Equal | 12,392 | 469 | 442 |
| Currency part differs | 2,702 | 175 | 87 |
| Compact part differs | 326 | 28 | 24 |
| Any difference | 2,834 | 188 | 100 |

The first row counts the locales where every pair is equal. 194 pairs and 15 locales differ in both parts.

In the tables, a pattern with special spaces or marks is shown as it is, then with escapes. `'.'` is a quoted dot.

### Currency part: 175 locales

| Case | Locales | In ICU4X's data |
| :--- | ---: | ---: |
| **A.** Compact currency is root's `¤ 0K` (`¤\u{00A0}0K`). The standard pattern is the language's own. | 119 | 31 |
| **B.** Compact currency comes from the base language. A regional locale changed the standard pattern. | 38 | 38 |
| **C.** The standard pattern is root's `¤ #,##0.00` (`¤\u{00A0}#,##0.00`). Compact currency is the language's own. | 10 | 10 |
| **D.** The standard pattern is for `arab` or `arabext` digits. Compact currency exists only for `latn`. | 6 | 6 |
| **E.** Both are the locale's own. | 2 | 2 |

- **A**: 91 of the 119 have their own compact currency patterns in the XML, as provisional data. With that data, every pair in these locales is equal.
- **B**: 26 `en` locales (`en-150` and others), `de-AT`, `de-LI`, `it-CH`, five `es` locales, `bn-IN`, `ms-BN`, `ta-MY`, `ta-SG`.
- **C**: `ha`, `ta`, `mn`, `quc`, `kek`, `sat` and four of their regional locales. In each, the XML keeps root's standard pattern with an inheritance marker.
- **D**: for `arab` digits, CLDR has a standard pattern and no compact currency patterns, so ICU4J takes the `latn` ones (`sd`, `ckb`). For `arabext`, CLDR points to the `latn` ones (`fa`).
- **E**: `kk-Arab` at every magnitude, `gl` in one pair.

| Case | Locale | Standard | Compact decimal | CLDR compact currency | Built pattern |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A | `kea`, 10^3 | `#,##0.00 ¤`, `#,##0.00\u{00A0}¤` | `0 mil`, `0\u{00A0}mil` | `¤ 0K`, `¤\u{00A0}0K` | `0 mil ¤`, `0\u{00A0}mil\u{00A0}¤` |
| B | `en-150`, 10^3 | `#,##0.00 ¤`, `#,##0.00\u{00A0}¤` | `0K` | `¤0K` | `0K ¤`, `0K\u{00A0}¤` |
| B | `de-AT`, 10^6 | `¤ #,##0.00`, `¤\u{00A0}#,##0.00` | `0 Mio'.'`, `0\u{00A0}Mio'.'` | `0 Mio'.' ¤`, `0\u{00A0}Mio'.'\u{00A0}¤` | `¤ 0 Mio'.'`, `¤\u{00A0}0\u{00A0}Mio'.'` |
| C | `ha`, 10^3 | `¤ #,##0.00`, `¤\u{00A0}#,##0.00` | `0K` | `¤0K` | `¤ 0K`, `¤\u{00A0}0K` |
| C | `mn`, 10^3 | `¤ #,##0.00`, `¤\u{00A0}#,##0.00` | `0 мян`, `0\u{00A0}мян` | `0 мян ¤`, `0\u{00A0}мян\u{00A0}¤` | `¤ 0 мян`, `¤\u{00A0}0\u{00A0}мян` |
| D | `sd`, 10^3 | `#,##0.00 ¤`, `#,##0.00\u{00A0}¤` | `0 هزار`, `0\u{00A0}هزار` | `¤ 0 هزار`, `¤\u{00A0}0\u{00A0}هزار` | `0 هزار ¤`, `0\u{00A0}هزار\u{00A0}¤` |

### Compact part: 28 locales

| Case | Locales | In ICU4X's data |
| :--- | ---: | ---: |
| **F.** Compact currency is root's `¤ 0K` (`¤\u{00A0}0K`). The compact decimal is the language's own. | 10 | 7 |
| **G.** The compact decimal is root's or a parent's. Compact currency is the locale's own. | 9 | 8 |
| **H.** Both are the locale's own. They differ at a few magnitudes. | 9 | 9 |

- **F**: in 8 of the 10, the locale's own compact currency is provisional and equals the built pattern. The other two are `ps` and `ps-PK`.
- **G** is the case that points at the compact decimal: `mi`, `xh`, `quc`, `kab`, `es-GT`, `es-PE`, `sat` and `sat-Olck`. In `mi`, 1.2 billion is `1.2G` as a plain number in both libraries. With EUR, ICU4J gives `€ 1.2B` (`€\u{00A0}1.2B`) and ICU4X gives `€ 1.2G` (`€\u{00A0}1.2G`). In `ak`, the ninth locale, the compact currency is the one that differs from its neighbors.
- **H**: compared with the neighbors in the same locale, the compact decimal stands out in `as`, `fo` and `mk`. The compact currency stands out in `he`, `kek` and `fa`. `mn` has both.

| Case | Locale | Standard | Compact decimal | CLDR compact currency | Built pattern |
| :--- | :--- | :--- | :--- | :--- | :--- |
| F | `lb`, 10^3 | `#,##0.00 ¤`, `#,##0.00\u{00A0}¤` | `0 Dsd'.'`, `0\u{00A0}Dsd'.'` | `¤ 0K`, `¤\u{00A0}0K` | `0 Dsd'.' ¤`, `0\u{00A0}Dsd'.'\u{00A0}¤` |
| G | `mi`, 10^9 | `¤ #,##0.00`, `¤\u{00A0}#,##0.00` | `0G` | `¤ 0B`, `¤\u{00A0}0B` | `¤ 0G`, `¤\u{00A0}0G` |
| G | `es-GT`, 10^4 | `¤#,##0.00` | `00 k`, `00\u{00A0}k` | `¤00K` | `¤00 k`, `¤00\u{00A0}k` |
| H | `fo`, 10^8 | `#,##0.00 ¤`, `#,##0.00\u{00A0}¤` | `000 mió`, `000\u{00A0}mió` | `000 mió'.' ¤`, `000\u{00A0}mió'.'\u{00A0}¤` | `000 mió ¤`, `000\u{00A0}mió\u{00A0}¤` |

The table of all 28 locales is at the end.

When these pairs started to differ, for the 18 locales of G and H and for `ps` and `ps-PK`:

- **August 2025**: CLDR regenerated the compact currency patterns from the compact decimal patterns. After that, the pairs had the same text in 15 of the 20 locales.
- **July 2026**: the Survey Tool data of CLDR 49 changed one pattern and not the other. The compact currency changed in `ak`, `fa`, `fa-AF`, `he`, `mi`, `mk`, `quc`, `xh`. The compact decimal changed in `as`, `fo`, `fo-DK`, `ps`, `ps-PK`. Both changed, to different text, in `kek` and `mn`.
- **The other 5**: in `kab`, the regeneration built the compact currency from an unconfirmed compact decimal and wrote it as approved, so only the currency pattern is shipped. `es-GT`, `es-PE`, `sat`, `sat-Olck` differed before it. Their files have no compact decimal patterns, so the regeneration skipped them.

### Sign

- **30 locales** (27 in ICU4X's data) have a standard pattern with its own negative form and compact currency patterns with none. ICU4J then puts the minus sign in front of the whole compact pattern. ICU4X uses the negative form of the standard pattern. 21 of these locales differ in nothing else.
- **`sw`, `sw-CD`, `sw-UG`**: the compact decimal and the compact currency patterns for thousands both have a negative form. ICU4X does not read the negative form of a compact pattern. So -1,200 is `elfu -1.2` (`elfu\u{00A0}-1.2`) in ICU4J and `-elfu 1.2` (`-elfu\u{00A0}1.2`) in ICU4X.

## By locale and numbering system

The CLDR JSON has number formats for a locale's default numbering system, for its native one, and for `latn`. That gives 778 combinations of locale and numbering system: one per locale, and a second one in 121 locales.

| | Combinations | Every pattern pair equal | A pattern pair differs |
| :--- | ---: | ---: | ---: |
| Default numbering system | 657 | 469 | 188 |
| Second numbering system | 121 | 98 | 23 |
| All | 778 | 567 | 211 |

- **The second system mostly repeats the default one.** 82 of the 121 have the same three patterns as the default system. No locale differs only in its second system.
- **Not counted**: the XML has number format blocks for 1,118 more combinations, in 60 locale files (`no` has 41 such numbering systems). The JSON does not have them.

The 23 second systems that differ are listed at the end.

### How much of a locale differs

| Part that differs | Combinations | Every pattern pair | Some pattern pairs | One pattern pair |
| :--- | ---: | ---: | ---: | ---: |
| Symbol side or spacing | 195 | 180 | 9 | 6 |
| Compact text | 36 | 6 | 25 | 5 |
| Any | 211 | 184 | 24 | 3 |

- **Symbol**: almost always every pattern pair, because the standard pattern sets the symbol's place for all magnitudes.
- **Text**: every pattern pair only in `kea`, `ksh`, `lb`, `se`, `se-FI` and `se-SE`, where the locale's own compact currency patterns are provisional. In the other locales it is one pattern pair (`fa`, `fa-AF`, `he`) up to 18 (`es-GT`, `fy`, `ug`).

## What a user sees

The standard notation is the same in both libraries. The compact notation is not.

| Case | Locale and amount | Standard notation | Compact, ICU4J | Compact, ICU4X |
| :--- | :--- | :--- | :--- | :--- |
| B | `en-DE`, 1,200 GBP | `1.200,00 £`, `1.200,00\u{00A0}£` | `£1,2K` | `1,2K £`, `1,2K\u{00A0}£` |
| B | `de-AT`, 1.2 million EUR | `€ 1.200.000,00`, `€\u{00A0}1.200.000,00` | `1,2 Mio. €`, `1,2\u{00A0}Mio.\u{00A0}€` | `€ 1,2 Mio.`, `€\u{00A0}1,2\u{00A0}Mio.` |
| A | `kea`, 1,200 EUR | `1 200,00 €`, `1\u{00A0}200,00\u{00A0}€` | `€ 1,2K`, `€\u{00A0}1,2K` | `1,2 mil €`, `1,2\u{00A0}mil\u{00A0}€` |
| C | `ha`, 1,200 EUR | `€ 1,200.00`, `€\u{00A0}1,200.00` | `€1.2K` | `€ 1.2K`, `€\u{00A0}1.2K` |
| C | `mn`, 1,200 EUR | `€ 1,200.00`, `€\u{00A0}1,200.00` | `1.2 мян €`, `1.2\u{00A0}мян\u{00A0}€` | `€ 1.2 мян`, `€\u{00A0}1.2\u{00A0}мян` |
| Sign | `nl`, -1,200 EUR | `€ -1.200,00`, `€\u{00A0}-1.200,00` | `-€ 1,2K`, `-€\u{00A0}1,2K` | `€ -1,2K`, `€\u{00A0}-1,2K` |

In each row, ICU4X's compact form puts the symbol and the sign where the standard form has them.

## Checked against the libraries

- **Plain compact numbers**: 12,639 of 12,648 outputs are the same in ICU4X and ICU4J (527 locales, 1.2 x 10^3 to 1.2 x 10^14, both signs). The 9 others are the negative thousands of the three `sw` locales.
- **Compact currency, EUR with its symbol**: 1,575 of 11,280 outputs differ, in 85 of 470 locales. For 11,248 outputs the patterns give one answer for every plural form, and the outputs follow it every time: 9,676 are the same and 1,572 differ. The other 32 depend on the plural form of the number and were not predicted.

## What this means

For ICU4X:

- Keep building the pattern. CLDR constructs these patterns the same way (CLDR-18840) and plans to put the construction in the spec (CLDR-19112). Where the result differs from ICU4J, it agrees with the same locale's standard currency format and plain compact numbers.
- One gap in the compact decimal: the negative form of a compact pattern is not read (`sw`).

For CLDR:

- **A, F**: in 92 of the 122 locales, the locale's own compact currency patterns equal the constructed ones but are provisional or unconfirmed, so root's patterns are shipped instead.
- **B, D, sign**: the construction did not reach these. The tool builds compact currency only where the locale file has compact decimal patterns, and only the positive form. The files of B, and of 25 more locales of A, have none. CLDR has no compact currency patterns for `arab` digits.
- **C, E, G, H** (25 locales): the locale's own compact currency differs from the constructed pattern. A vetter has to say which side is right before the patterns are constructed again.
- **G, H**: most of these differences are newer than the regeneration and came with Survey Tool data. CLDR-19112 plans to hide the constructed patterns from the Survey Tool and to test them.

## Related CLDR tickets

| Ticket | What it has |
| :--- | :--- |
| [CLDR-19112](https://unicode-org.atlassian.net/browse/CLDR-19112), [CLDR-18946](https://unicode-org.atlassian.net/browse/CLDR-18946) | Compact currency as constructed data, hidden from the Survey Tool. CLDR-19112 is accepted for CLDR 50. |
| [CLDR-19953](https://unicode-org.atlassian.net/browse/CLDR-19953) | The compact part differences of G, H and `ps`, row by row, for a vetter's review. Filed on 2026-12-10. |
| [CLDR-19905](https://unicode-org.atlassian.net/browse/CLDR-19905) | Audit of the `alphaNextToNumber` patterns. Has `ak`, `xh` and `mn` at 10^14. |
| [CLDR-10718](https://unicode-org.atlassian.net/browse/CLDR-10718), [CLDR-18009](https://unicode-org.atlassian.net/browse/CLDR-18009) | The sign in compact currency (`nl`, `en_NL`, `es_PY`). |
| [CLDR-19617](https://unicode-org.atlassian.net/browse/CLDR-19617), [CLDR-19631](https://unicode-org.atlassian.net/browse/CLDR-19631) | The proposal to build compact currency from the two patterns. CLDR-19631 has the differences of July 2026: `fa`, `no`. |

Before CLDR-19953, no CLDR ticket had the other compact part differences of cases G and H (searched on 2026-12-10).

## The 827 conformance rows

| Rows | Locales | Case |
| ---: | :--- | :--- |
| 726 | `ar`, `he`, `fy`, `nl`, `lo` | Sign |
| 24 | `fy`, `ps` | F |
| 14 | `ha`, `ta`, `mn` | C |
| 14 | `sd`, `fa` | D |
| 6 | `sw` | Negative form of a compact pattern |
| 43 | `bn`, `km`, `si` | No pattern difference. The `alt="alphaNextToNumber"` form, not covered here. |

The test data has few magnitudes per locale. `as`, `de-CH`, `gl` and `mk` are in it and differ here, but only at magnitudes or plural forms the data does not have.

## Not checked

- Amounts shown with an ISO code or a letter symbol (the `alt="alphaNextToNumber"` forms), accounting, long compact forms, other numbering systems.
- Per-currency patterns. CLDR 49 has 8 of them, for example EUR in `en-150`, which is why the `en-DE` row above uses GBP. ICU4J uses them and ICU4X does not read them. The comparison uses the general patterns.
- Which text is right in a locale. The data shows where each value comes from, not what a speaker expects.

## Details

<details>
<summary>How it was computed</summary>

The scripts are not part of this change.

1. For each locale, magnitude and plural form: read the three patterns from the CLDR 49.0.0 JSON, build the pattern, compare.
2. For each pattern: find the locale file it comes from in the `release-49` XML. Elements with `draft="provisional"` or `draft="unconfirmed"` are skipped, as CLDR JSON and ICU do. They are kept aside to see what the locale would have with them.
3. Format 1.2 x 10^3 to 1.2 x 10^14, positive and negative, in every locale with ICU4X and ICU4J, as a plain number and with EUR. Compare the text around the digits. Only locales that both libraries have data for are compared. For EUR, a locale also needs the same standard notation in both and a symbol without letters.
4. For the provisional compact currency patterns: find the commit that first added a block of them to each locale file (`git log -S` up to `release-49`). In 69 of 71 files it is "CLDR-5390 added constructed data, marked as provisional" (2015). 807 of the 1,368 provisional patterns in these files still have the value of that commit.
5. CLDR's construction: read `GenerateDerivedMain.java` at `release-49`.
6. For the 20 locales of G, H and `ps`: read the three patterns before and after CLDR's regeneration (`e2e3ca6e68`), before and after the Survey Tool import of CLDR 49 (`03725842ae`), and at `release-49`.
7. For each locale and each numbering system in the JSON: the same comparison, with the values read from the XML and checked against the JSON.
8. CLDR `main`: compare the git hashes of the files in `common/main` and `common/supplemental` at `35c3aa341c` with `release-49`.

</details>

<details>
<summary>Case A: 119 locales</summary>

In ICU4X's data (31): `bho`, `bua`, `doi`, `kea`, `ki`, `ks`, `ks-Arab`, `ksh`, `kxv-Deva`, `kxv-Orya`, `kxv-Telu`, `lb`, `lij`, `mt`, `nds`, `nds-NL`, `oc`, `oc-ES`, `pms`, `prg`, `sa`, `st`, `st-LS`, `su`, `su-Latn`, `szl`, `tn`, `tn-BW`, `tyv`, `ug`, `vmw`

Not in ICU4X's data (88): `agq`, `asa`, `az-Cyrl`, `bas`, `bem`, `bez`, `bm`, `ccp`, `ccp-IN`, `cgg`, `dav`, `dje`, `dua`, `dyo`, `dz`, `ebu`, `ewo`, `ff`, `ff-Latn`, `ff-Latn-BF`, `ff-Latn-CM`, `ff-Latn-GH`, `ff-Latn-GM`, `ff-Latn-GN`, `ff-Latn-GW`, `ff-Latn-LR`, `ff-Latn-MR`, `ff-Latn-NE`, `ff-Latn-NG`, `ff-Latn-SL`, `guz`, `gv`, `haw`, `jmc`, `kab`, `kam`, `kde`, `khq`, `kl`, `kln`, `ksb`, `ksf`, `kw`, `lg`, `ln`, `ln-AO`, `ln-CF`, `ln-CG`, `lu`, `luo`, `luy`, `mas`, `mas-TZ`, `mer`, `mua`, `naq`, `nd`, `nmg`, `nus`, `nyn`, `rn`, `rof`, `rwk`, `saq`, `sbp`, `se`, `se-FI`, `se-SE`, `seh`, `ses`, `sg`, `shi`, `shi-Latn`, `shi-Tfng`, `smn`, `sn`, `teo`, `teo-KE`, `tok`, `twq`, `tzm`, `vai`, `vai-Latn`, `vai-Vaii`, `vun`, `xog`, `yav`, `zgh`

Every pair is equal with the provisional data (91): `agq`, `asa`, `az-Cyrl`, `bas`, `bem`, `bez`, `bm`, `cgg`, `dav`, `dje`, `dua`, `dyo`, `dz`, `ebu`, `ewo`, `ff`, `ff-Latn`, `ff-Latn-BF`, `ff-Latn-CM`, `ff-Latn-GH`, `ff-Latn-GM`, `ff-Latn-GN`, `ff-Latn-GW`, `ff-Latn-LR`, `ff-Latn-MR`, `ff-Latn-NE`, `ff-Latn-NG`, `ff-Latn-SL`, `guz`, `gv`, `haw`, `jmc`, `kab`, `kam`, `kde`, `kea`, `khq`, `ki`, `kl`, `kln`, `ksb`, `ksf`, `ksh`, `lb`, `lg`, `lij`, `ln`, `ln-AO`, `ln-CF`, `ln-CG`, `lu`, `luo`, `luy`, `mas`, `mas-TZ`, `mer`, `mt`, `mua`, `naq`, `nd`, `nmg`, `nus`, `nyn`, `oc`, `rn`, `rof`, `rwk`, `saq`, `sbp`, `se`, `se-FI`, `se-SE`, `seh`, `ses`, `sg`, `shi`, `shi-Latn`, `shi-Tfng`, `sn`, `teo`, `teo-KE`, `twq`, `tzm`, `ug`, `vai`, `vai-Latn`, `vai-Vaii`, `vun`, `xog`, `yav`, `zgh`

</details>

<details>
<summary>Case B: 38 locales</summary>

In ICU4X's data (38): `bn-IN`, `de-AT`, `de-LI`, `en-150`, `en-AT`, `en-BE`, `en-CH`, `en-CZ`, `en-DE`, `en-DK`, `en-EE`, `en-ES`, `en-FI`, `en-FR`, `en-GE`, `en-HU`, `en-IT`, `en-LT`, `en-LV`, `en-MV`, `en-NL`, `en-NO`, `en-PL`, `en-PT`, `en-RO`, `en-SE`, `en-SI`, `en-SK`, `en-UA`, `es-AR`, `es-CO`, `es-GQ`, `es-PY`, `es-UY`, `it-CH`, `ms-BN`, `ta-MY`, `ta-SG`

</details>

<details>
<summary>Case C: 10 locales</summary>

In ICU4X's data (10): `ha`, `ha-GH`, `ha-NE`, `kek`, `mn`, `quc`, `sat`, `sat-Olck`, `ta`, `ta-LK`

</details>

<details>
<summary>Case D: 6 locales</summary>

In ICU4X's data (6): `ckb`, `ckb-IR`, `fa`, `fa-AF`, `sd`, `sd-Arab`

</details>

<details>
<summary>Case E: 2 locales</summary>

In ICU4X's data (2): `gl`, `kk-Arab`

</details>

<details>
<summary>Case F: 10 locales</summary>

In ICU4X's data (7): `fy`, `kea`, `ksh`, `lb`, `ps`, `ps-PK`, `ug`

Not in ICU4X's data (3): `se`, `se-FI`, `se-SE`

Every pair is equal with the provisional data (8): `fy`, `kea`, `ksh`, `lb`, `se`, `se-FI`, `se-SE`, `ug`

</details>

<details>
<summary>Case G: 9 locales</summary>

In ICU4X's data (8): `ak`, `es-GT`, `es-PE`, `mi`, `quc`, `sat`, `sat-Olck`, `xh`

Not in ICU4X's data (1): `kab`

</details>

<details>
<summary>Case H: 9 locales</summary>

In ICU4X's data (9): `as`, `fa`, `fa-AF`, `fo`, `fo-DK`, `he`, `kek`, `mk`, `mn`

</details>

<details>
<summary>Sign: 30 locales whose compact currency patterns have no negative form</summary>

`ar`, `ar-AE`, `ar-DZ`, `ar-EH`, `ar-LY`, `ar-MA`, `ar-TN`, `blo`, `de-CH`, `en-CH`, `en-NL`, `es-CL`, `es-EC`, `es-PY`, `es-VE`, `fy`, `he`, `ie`, `it-CH`, `kl`, `lo`, `luy`, `nl`, `nl-AW`, `nl-BE`, `nl-BQ`, `nl-CW`, `nl-SR`, `nl-SX`, `sg`

</details>

<details>
<summary>The 21 locales with a `0` pattern</summary>

`bs-Cyrl`, `de`, `de-AT`, `de-BE`, `de-CH`, `de-IT`, `de-LI`, `de-LU`, `eu`, `gl`, `ja`, `rm`, `vec`, `zh`, `zh-Hans`, `zh-Hans-HK`, `zh-Hans-MO`, `zh-Hans-MY`, `zh-Hans-SG`, `zh-Hant`, `zh-Hant-MY`

</details>

<details>
<summary>All 28 locales with a compact part difference</summary>

| Case | Locales | Magnitudes | Compact decimal | CLDR compact currency | Note |
| :--- | :--- | :--- | :--- | :--- | :--- |
| F | `fy` | 10^6 to 10^14 | `0 mln'.'`, `0\u{00A0}mln'.'` | `¤ 0M`, `¤\u{00A0}0M` | Own compact currency is provisional: `¤ 0 mln'.'`, `¤\u{00A0}0\u{00A0}mln'.'` |
| F | `kea` | 10^3 to 10^14 | `0 mil`, `0\u{00A0}mil` | `¤ 0K`, `¤\u{00A0}0K` | Own compact currency is provisional: `0 mil ¤`, `0\u{00A0}mil\u{00A0}¤` |
| F | `ksh` | 10^3 to 10^14 | `0 tsd`, `0\u{00A0}tsd` | `¤ 0K`, `¤\u{00A0}0K` | Own compact currency is provisional: `0 tsd ¤`, `0\u{00A0}tsd\u{00A0}¤` |
| F | `lb` | 10^3 to 10^14 | `0 Dsd'.'`, `0\u{00A0}Dsd'.'` | `¤ 0K`, `¤\u{00A0}0K` | Own compact currency is provisional: `0 Dsd'.' ¤`, `0\u{00A0}Dsd'.'\u{00A0}¤` |
| F | `se`, `se-FI`, `se-SE` | 10^3 to 10^14 | `0 dt`, `0\u{00A0}dt` | `¤ 0K`, `¤\u{00A0}0K` | Own compact currency is provisional: `0 dt ¤`, `0\u{00A0}dt\u{00A0}¤` |
| F | `ug` | 10^3 to 10^11 | `0مىڭ` | `¤ 0K`, `¤\u{00A0}0K` | Own compact currency is provisional: `¤0مىڭ` |
| F | `ps`, `ps-PK` | 10^3 to 10^8 | `0 زره`, `0\u{00A0}زره` | `¤ 0K`, `¤\u{00A0}0K` | The XML keeps root's compact currency with an inheritance marker. |
| G | `mi` | 10^9 to 10^11 | `0G` | `¤ 0B`, `¤\u{00A0}0B` | The compact decimal is root's. |
| G | `xh` | 10^9 to 10^11 | `0G` | `¤0B` | The compact decimal is root's. |
| G | `quc` | 10^9 to 10^11 | `0G` | `¤0M'.'M'.'` | The compact decimal is root's. |
| G | `kab` | 10^3 to 10^5, 10^9 to 10^11 | `0K` | `0G¤` | The compact decimal is root's. The locale's own, `0G`, is unconfirmed. |
| G | `es-GT` | 10^3 to 10^11 | `00 k`, `00\u{00A0}k` | `¤00K` | The compact decimal comes from `es-419` and `es`. |
| G | `es-PE` | 10^4, 10^5, 10^10, 10^11 | `00 k`, `00\u{00A0}k` | `¤ 00 K`, `¤\u{00A0}00\u{00A0}K` | The compact decimal comes from `es-419` and `es`. |
| G | `sat`, `sat-Olck` | 10^3, 10^5 | `0K` | `¤ 0 ᱜᱮᱞᱥᱟᱭ`, `¤\u{00A0}0\u{00A0}ᱜᱮᱞᱥᱟᱭ` | The compact decimal is root's. The compact currency has root's `K` at 10^4. |
| G | `ak` | 10^10 | `00G` | `¤00B` | The compact currency has `G` at 10^9 and 10^11. |
| H | `as` | 10^9 and 10^14, plural form `one` | `0 শঃকোঃ`, `0\u{00A0}শঃকোঃ` | `¤ 0 শঃ কোঃ`, `¤\u{00A0}0\u{00A0}শঃ\u{00A0}কোঃ` | The decimal's `other` form has the inner space. |
| H | `fo`, `fo-DK` | 10^8, 10^11 | `000 mió`, `000\u{00A0}mió` | `000 mió'.' ¤`, `000\u{00A0}mió'.'\u{00A0}¤` | The decimal has the dot at 10^6 and 10^7. |
| H | `mk` | 10^8, 10^11 | `000 М`, `000\u{00A0}М` | `000 мил'.' ¤`, `000\u{00A0}мил'.'\u{00A0}¤` | The decimal has `мил.` at 10^6 and 10^7. |
| H | `mn` | 10^11, 10^13, 10^14 | `000 т'.'бум`, `000\u{00A0}т'.'бум` | `000 тэрбум ¤`, `000\u{00A0}тэрбум\u{00A0}¤` | The decimal has `тэрбум` at 10^9 and 10^10. |
| H | `he` | 10^3, plural form `one` | `0K‏`, `0K\u{200F}` | `‏0 א׳‏ ‏¤`, `\u{200F}0\u{00A0}א׳\u{200F}\u{00A0}\u{200F}¤` | The other plural forms have `K` in both. |
| H | `kek` | 10^9 to 10^11 | `0M'.'M'.'` | `¤0 M'.'M'.'`, `¤0\u{00A0}M'.'M'.'` | Below 10^9 the compact currency has the space after the symbol. |
| H | `fa`, `fa-AF` | 10^3, plural form `one` | `0 هزار`, `0\u{00A0}هزار` | `0K¤` | The `other` form has the same text as the decimal. |

</details>

<details>
<summary>The 23 second numbering systems that differ</summary>

- Equal in the second system and not in the default one: `latn` in `sd`, `sd-Arab`, `ckb` and `ckb-IR`, and `tamldec` in `ta`, `ta-LK`, `ta-MY` and `ta-SG`.
- The JSON has no compact currency patterns under `arab`. The 32 `arab` combinations are compared with the `latn` ones of the same locale, which is what ICU4J uses.

| Locale | Numbering system | Pattern pairs that differ | Part |
| :--- | :--- | ---: | :--- |
| `as` | `latn` | 2 of 24 | text |
| `bho` | `latn` | 12 of 12 | symbol |
| `bn-IN` | `beng` | 24 of 24 | symbol |
| `ccp` | `latn` | 6 of 12 | symbol |
| `ccp-IN` | `latn` | 6 of 12 | symbol |
| `doi` | `deva` | 12 of 12 | symbol |
| `dz` | `latn` | 12 of 12 | symbol |
| `fa` | `latn` | 1 of 24 | symbol and text |
| `fa-AF` | `latn` | 24 of 24 | symbol and text |
| `ks` | `latn` | 12 of 12 | symbol |
| `ks-Arab` | `latn` | 12 of 12 | symbol |
| `kxv-Deva` | `deva` | 12 of 12 | symbol |
| `kxv-Orya` | `orya` | 12 of 12 | symbol |
| `kxv-Telu` | `telu` | 12 of 12 | symbol |
| `ps` | `latn` | 11 of 21 | text |
| `ps-PK` | `latn` | 11 of 21 | text |
| `sa` | `latn` | 12 of 12 | symbol |
| `sat` | `latn` | 6 of 16 | symbol and text |
| `sat-Olck` | `latn` | 6 of 16 | symbol and text |
| `ug` | `arabext` | 21 of 21 | symbol and text |
| `vai` | `vaii` | 12 of 12 | symbol |
| `vai-Latn` | `vaii` | 12 of 12 | symbol |
| `vai-Vaii` | `vaii` | 12 of 12 | symbol |

</details>
