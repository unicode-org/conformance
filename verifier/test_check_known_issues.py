import os
import sys
import unittest

_VERIFIER_DIR = os.path.dirname(os.path.abspath(__file__))
if _VERIFIER_DIR not in sys.path:
    sys.path.insert(0, _VERIFIER_DIR)

_PREV_CWD = os.getcwd()
try:
    os.chdir(_VERIFIER_DIR)
    import check_known_issues as cki
finally:
    os.chdir(_PREV_CWD)


class CheckKnownIssuesTest(unittest.TestCase):
    def test_langname_brackets_nested_ascii(self):
        test = {
            'result': 'English (Myanmar (Burma))',
            'expected': 'English (Myanmar [Burma])',
        }
        self.assertEqual(
            cki.langname_brackets(test),
            cki.knownIssueType.langnames_bracket_parens,
        )

    def test_langname_brackets_secondary_ascii(self):
        test = {
            'result': 'španielčina (mexická) (cyrilika)',
            'expected': 'španielčina [mexická] (cyrilika)',
        }
        self.assertEqual(
            cki.langname_brackets(test),
            cki.knownIssueType.langnames_bracket_parens,
        )

    def test_langname_brackets_fullwidth_cjk(self):
        test = {
            'result': '印地语（拉丁字母）',
            'expected': '印地语［拉丁字母］',
        }
        self.assertEqual(
            cki.langname_brackets(test),
            cki.knownIssueType.langnames_bracket_parens,
        )

    def test_langname_brackets_preserves_matching_brackets(self):
        self.assertEqual(
            cki.langname_brackets({
                'result': 'X [IPA] (Burma)',
                'expected': 'X [IPA] [Burma]',
            }),
            cki.knownIssueType.langnames_bracket_parens,
        )
        self.assertEqual(
            cki.langname_brackets({
                'result': '印地语［中文］（拉丁字母）',
                'expected': '印地语［中文］［拉丁字母］',
            }),
            cki.knownIssueType.langnames_bracket_parens,
        )

    def test_langname_brackets_no_false_positive(self):
        self.assertIsNone(
            cki.langname_brackets({
                'result': 'English (Myanmar [Burma])',
                'expected': 'English (Myanmar [Burma])',
            })
        )
        self.assertIsNone(
            cki.langname_brackets({
                'result': 'English (Burma)',
                'expected': 'English (Myanmar)',
            })
        )
        self.assertIsNone(
            cki.langname_brackets({
                'result': 'English [Burma]',
                'expected': 'English (Burma)',
            })
        )
        self.assertIsNone(
            cki.langname_brackets({
                'result': '印地语［拉丁字母］',
                'expected': '印地语（拉丁字母）',
            })
        )
        self.assertIsNone(
            cki.langname_brackets({
                'result': 'English (Burma)',
                'expected': 'English [Spain]',
            })
        )

    def test_datetime_arabic_letter_mark_only(self):
        self.assertEqual(
            cki.dt_check_arabic_letter_mark(
                'غرينتش\u061c+١٠:٣٠',
                'غرينتش+١٠:٣٠',
            ),
            cki.knownIssueType.datetime_fmt_arabic_letter_mark,
        )
        # Pure ALM diff should not be misclassified as comma or alternate long form.
        self.assertIsNone(
            cki.dt_check_arabic_comma(
                'غرينتش\u061c+١٠:٣٠',
                'غرينتش+١٠:٣٠',
            )
        )
        self.assertIsNone(
            cki.dt_check_for_alternate_long_form(
                'غرينتش\u061c+١٠:٣٠',
                'غرينتش+١٠:٣٠',
            )
        )

    def test_datetime_arabic_comma_with_alm(self):
        self.assertEqual(
            cki.dt_check_arabic_comma(
                '٢٤\u200f/٩، ١٢:٠٠:٠٠ ص غرينتش\u061c+٠',
                '٢٤\u200f/٩, ١٢:٠٠:٠٠ ص غرينتش+٠',
            ),
            cki.knownIssueType.datetime_fmt_arabic_comma,
        )

    def test_datetime_alternate_long_form_arabic_with_alm(self):
        self.assertEqual(
            cki.dt_check_for_alternate_long_form(
                '٢٤ رمضان في ١٢:٠٠:٠٠ ص غرينتش\u061c+٠',
                '٢٤ رمضان، ١٢:٠٠:٠٠ ص غرينتش+٠',
            ),
            cki.knownIssueType.datetime_fmt_at_inserted,
        )


if __name__ == '__main__':
    unittest.main()
