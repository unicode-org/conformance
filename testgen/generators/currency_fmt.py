# -*- coding: utf-8 -*-
"""Generates currency formatting tests from the CLDR currency test data.

The source is the set of TSV files in CLDR's common/testData/currency. A copy
of those files is expected in <icu_version>/currency. Each data line is:

  locale, currency, currency_format_length, currency_format_type,
  currency_display, input, expected

Each line becomes one test. The CLDR dimensions are given both as ECMA-402
style options and as an ICU number skeleton, like the number_fmt tests.

The CLDR generator formats with ICU's default half-even rounding, so the
tests emit roundingMode "halfEven" for both standard and compact formats.
"""
import glob
import logging
import os

from generators.base import DataGenerator

# Directory with the CLDR TSV files, under the ICU version directory.
SOURCE_DIR = "currency"

TEST_FILE = "currency_fmt_test.json"
VERIFY_FILE = "currency_fmt_verify.json"

COLUMNS = [
    "locale",
    "currency",
    "currency_format_length",
    "currency_format_type",
    "currency_display",
    "input",
    "expected",
]

# CLDR currency_display -> (ECMA-402 currencyDisplay, ICU skeleton stem).
# "noCurrency" is not an ECMA-402 value. It is UnitWidth.HIDDEN in ICU.
CURRENCY_DISPLAY = {
    "symbol": ("symbol", "unit-width-short"),
    "symbolNarrow": ("narrowSymbol", "unit-width-narrow"),
    "code": ("code", "unit-width-iso-code"),
    "name": ("name", "unit-width-full-name"),
    "noCurrency": ("noCurrency", "unit-width-hidden"),
}

# CLDR currency_format_type -> (ECMA-402 currencySign, ICU skeleton stem).
CURRENCY_FORMAT_TYPE = {
    "standard": ("standard", None),
    "accounting": ("accounting", "sign-accounting"),
}

# CLDR currency_format_length -> (ECMA-402 options, ICU skeleton stem).
CURRENCY_FORMAT_LENGTH = {
    "": ({}, None),
    "short": ({"notation": "compact", "compactDisplay": "short"}, "compact-short"),
}


class CurrencyFmtGenerator(DataGenerator):
    def process_test_data(self):
        source_path = os.path.join(self.icu_version, SOURCE_DIR)
        source_files = sorted(glob.glob(os.path.join(source_path, "*.tsv")))
        if not source_files:
            # Most ICU versions have no CLDR currency test data.
            logging.debug("No currency test data in %s", source_path)
            return None

        rows = []
        for source_file in source_files:
            rows.extend(self.read_tsv(source_file))

        max_digits = self.computeMaxDigitsForCount(len(rows))
        test_list = []
        verify_list = []
        for row in rows:
            options, skeleton = self.options_and_skeleton(row)
            if options is None:
                continue

            label = str(len(test_list)).rjust(max_digits, "0")
            test_list.append(
                {
                    "label": label,
                    "locale": row["locale"].replace("_", "-"),
                    "skeleton": skeleton,
                    "input": row["input"],
                    "options": options,
                }
            )
            verify_list.append({"label": label, "verify": row["expected"]})

        json_test = {
            "Test scenario": "currency_fmt",
            "test_type": "currency_fmt",
            "description": "Currency formatter test cases from the CLDR currency test data. The skeleton entry is the ICU number skeleton, and the option entries follow ECMA-402 where it has a matching option.",
            "source": {"repository": "cldr", "path": "common/testData/currency"},
            "url": "https://github.com/unicode-org/cldr/tree/main/common/testData/currency",
            "tests": self.sample_tests(test_list),
        }
        json_verify = {
            "Test scenario": "currency_fmt",
            "test_type": "currency_fmt",
            "verifications": self.sample_tests(verify_list),
        }

        self.saveJsonFile(TEST_FILE, json_test)
        self.saveJsonFile(VERIFY_FILE, json_verify)

        logging.info(
            "Currency Format Test (%s): %d tests created from %d files",
            self.icu_version,
            len(test_list),
            len(source_files),
        )
        return None

    def read_tsv(self, path):
        # Returns one dictionary per data line. The expected value can start
        # or end with a space or a no-break space, so nothing is stripped.
        with open(path, encoding="utf-8") as tsv_file:
            lines = tsv_file.read().split("\n")

        rows = []
        for line_number, line in enumerate(lines, start=1):
            if not line or line.startswith("#"):
                continue
            values = line.split("\t")
            if len(values) != len(COLUMNS):
                logging.error(
                    "%s:%d: expected %d columns, found %d",
                    path,
                    line_number,
                    len(COLUMNS),
                    len(values),
                )
                continue
            rows.append(dict(zip(COLUMNS, values)))
        return rows

    def options_and_skeleton(self, row):
        try:
            display, display_stem = CURRENCY_DISPLAY[row["currency_display"]]
            sign, sign_stem = CURRENCY_FORMAT_TYPE[row["currency_format_type"]]
            length_options, length_stem = CURRENCY_FORMAT_LENGTH[
                row["currency_format_length"]
            ]
        except KeyError as error:
            logging.warning("Unknown currency dimension value %s in %s", error, row)
            return None, None

        options = {
            "style": "currency",
            "currency": row["currency"],
            "currencyDisplay": display,
            "currencySign": sign,
            "roundingMode": "halfEven",
        }
        options.update(length_options)

        stems = ["currency/" + row["currency"], display_stem, sign_stem, length_stem]
        skeleton = " ".join(stem for stem in stems if stem)
        return options, skeleton
