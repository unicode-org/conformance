# -*- coding: utf-8 -*-
"""Generates decimal formatting tests from the CLDR decimal test data.

The source is the set of TSV files in CLDR's common/testData/decimal. A copy
of those files is expected in <icu_version>/decimal. Each data line is:

  locale, number_format, format_length, input, expected

Each line becomes one test. The CLDR dimensions are given both as ECMA-402
style options and as an ICU number skeleton, like the number_fmt tests.

The CLDR generator formats with the ICU defaults, so the tests state those
defaults as options: at most 6 fraction digits with half-even rounding for the
standard, percent and scientific formats, and half-even rounding for the
compact formats. Compact precision (round to an integer, keeping at least 2
significant digits) is left implicit, since it has no ECMA-402 option.
"""
import glob
import logging
import os

from generators.base import DataGenerator

# Directory with the CLDR TSV files, under the ICU version directory.
SOURCE_DIR = "decimal"

TEST_TYPE = "cldr_decimal_fmt"
TEST_FILE = "cldr_decimal_fmt_test.json"
VERIFY_FILE = "cldr_decimal_fmt_verify.json"

COLUMNS = ["locale", "number_format", "format_length", "input", "expected"]

# The ICU default precision for non-compact formats.
DEFAULT_ROUNDING = {"maximumFractionDigits": 6, "roundingMode": "halfEven"}
DEFAULT_ROUNDING_STEMS = [".######", "rounding-mode-half-even"]

# (CLDR number_format, CLDR format_length) -> (ECMA-402 options, ICU skeleton stems).
FORMATS = {
    ("decimal", ""): (dict(DEFAULT_ROUNDING), DEFAULT_ROUNDING_STEMS),
    ("decimal", "short"): (
        {
            "notation": "compact",
            "compactDisplay": "short",
            "roundingMode": "halfEven",
        },
        ["compact-short"],
    ),
    ("decimal", "long"): (
        {
            "notation": "compact",
            "compactDisplay": "long",
            "roundingMode": "halfEven",
        },
        ["compact-long"],
    ),
    # ICU multiplies by 100 (scale/100), as ECMA-402 does for style percent.
    ("percent", ""): (
        dict({"style": "percent"}, **DEFAULT_ROUNDING),
        ["percent", "scale/100"] + DEFAULT_ROUNDING_STEMS,
    ),
    ("scientific", ""): (
        dict({"notation": "scientific"}, **DEFAULT_ROUNDING),
        ["scientific"] + DEFAULT_ROUNDING_STEMS,
    ),
}


class CldrDecimalFmtGenerator(DataGenerator):
    def process_test_data(self):
        source_path = os.path.join(self.icu_version, SOURCE_DIR)
        source_files = sorted(glob.glob(os.path.join(source_path, "*.tsv")))
        if not source_files:
            # Most ICU versions have no CLDR decimal test data.
            logging.debug("No decimal test data in %s", source_path)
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
            "Test scenario": TEST_TYPE,
            "test_type": TEST_TYPE,
            "description": "Decimal formatter test cases from the CLDR decimal test data. The skeleton entry is the ICU number skeleton, and the option entries follow ECMA-402. The options state the ICU default precision that the CLDR data was made with.",
            "source": {"repository": "cldr", "path": "common/testData/decimal"},
            "url": "https://github.com/unicode-org/cldr/tree/main/common/testData/decimal",
            "tests": self.sample_tests(test_list),
        }
        json_verify = {
            "Test scenario": TEST_TYPE,
            "test_type": TEST_TYPE,
            "verifications": self.sample_tests(verify_list),
        }

        self.saveJsonFile(TEST_FILE, json_test)
        self.saveJsonFile(VERIFY_FILE, json_verify)

        logging.info(
            "CLDR Decimal Format Test (%s): %d tests created from %d files",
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
            row = dict(zip(COLUMNS, values))
            if row == dict(zip(COLUMNS, COLUMNS)):
                # The header line.
                continue
            rows.append(row)
        return rows

    def options_and_skeleton(self, row):
        key = (row["number_format"], row["format_length"])
        if key not in FORMATS:
            logging.warning("Unknown decimal dimension values %s in %s", key, row)
            return None, None
        options, stems = FORMATS[key]
        return dict(options), " ".join(stems)
