import 'dart:async';
import 'dart:convert';

import 'package:dart_executor/collator.dart';
import 'package:dart_executor/datetime_format.dart';
import 'package:dart_executor/lang_names.dart';
import 'package:dart_executor/likely_subtags.dart';
import 'package:dart_executor/numberformat.dart';
import 'package:dart_executor/plural_rules.dart';
import 'package:intl4x/datetime_format.dart';
import 'package:meta/meta.dart';
import 'package:test/test.dart';

/// Run using `dart --enable-experiment=record-use test -p chrome` for dart_web
/// and `dart --enable-experiment=record-use test` for dart_native

void main() {
  testWithFormatting('Check number format output', () {
    final inputLine = {
      'label': '4195',
      'locale': 'es-MX',
      'skeleton': 'unit-width-narrow .000 latin',
      'input': '91827.3645',
      'options': {
        'unitDisplay': 'narrow',
        'currencyDisplay': 'narrowSymbol',
        'minimumFractionDigits': 2,
        'maximumFractionDigits': 3,
        'numberingSystem': 'latn',
      },
    };
    final outputLine = testDecimalFormatWrapped(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], '91,827.364');
  });

  testWithFormatting('Check collation output', () {
    final inputLine = {
      'label': '0001443',
      's1': '\t!',
      's2': '\t?',
      'line': 11,
      'source_file': 'CollationTest_SHIFTED_SHORT.txt',
      'ignorePunctuation': true,
      'hexhash': '902804509fbe1fafcb7c9de66b632474ebde8490',
    };
    final outputLine = testCollation(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], true);
  });

  testWithFormatting('Check collation tertiary strength', () {
    final inputLine = {
      'label': '00926',
      'locale': 'da',
      'strength': 'tertiary',
      'compare_type': '<',
      's1': 'ANDRE',
      's2': 'ANDRÉ',
    };
    final outputLine = testCollation(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], true);
  });

  testWithFormatting('Check collation caseFirst and numeric options', () {
    final caseFirstInput = {
      'label': 'case_first',
      'locale': 'en',
      'caseFirst': 'upper',
      'compare_type': '<',
      's1': 'A',
      's2': 'a',
    };
    final caseFirstOutput = jsonDecode(
      testCollation(jsonEncode(caseFirstInput)),
    ) as Map<String, dynamic>;
    expect(caseFirstOutput['result'], true);

    final numericOffInput = {
      'label': 'numeric_off',
      'locale': 'en',
      'numeric': 'off',
      'compare_type': '<',
      's1': '10',
      's2': '2',
    };
    final numericOffOutput = jsonDecode(
      testCollation(jsonEncode(numericOffInput)),
    ) as Map<String, dynamic>;
    expect(numericOffOutput['result'], true);

    final numericOnInput = {
      'label': 'numeric_on',
      'locale': 'en',
      'numeric': 'on',
      'compare_type': '<',
      's1': '2',
      's2': '10',
    };
    final numericOnOutput = jsonDecode(
      testCollation(jsonEncode(numericOnInput)),
    ) as Map<String, dynamic>;
    expect(numericOnOutput['result'], true);
  });

  testWithFormatting('Check langnames output', () {
    final inputLine = {
      'label': '0001',
      'language_label': 'es',
      'locale_label': 'en',
      'languageDisplay': 'standard',
      'hexhash': 'd7f75c25feb271aac415acd19f0fe3954551ce0c',
    };
    final outputLine = testLangNames(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], 'Spanish');
  });

  testWithFormatting('Check langnames underscore locale', () {
    final inputLine = {
      'label': '0002',
      'language_label': 'es',
      'locale_label': 'zh_Hans',
      'languageDisplay': 'standard',
    };
    final outputLine = testLangNames(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], '西班牙语');
  });

  testWithFormatting('Check datetime format calendar and hourCycle', () {
    final inputLine = {
      'label': '075',
      'locale': 'en',
      'input_string': '2000-01-01T00:00:00Z',
      'options': {
        'timeZone': 'Etc/GMT',
        'calendar': 'gregory',
        'hourCycle': 'h23',
        'semanticSkeleton': 'T',
        'semanticSkeletonLength': 'long',
      },
      'tz_offset_secs': 0,
    };
    final outputLine = testDateTimeFmt(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], '00:00:00');
  });

  testWithFormatting('Check likely subtags maximize', () {
    final inputLine = {
      'label': 'subtags_max',
      'locale': 'en',
      'option': 'maximize',
    };
    final outputLine = testLikelySubtags(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], 'en-Latn-US');
  });

  testWithFormatting('Check likely subtags minimize', () {
    final inputLine = {
      'label': 'subtags_min',
      'locale': 'en-Latn-US',
      'option': 'minimize',
    };
    final outputLine = testLikelySubtags(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], 'en');
  });

  testWithFormatting('Check datetime format with timezone', () {
    final inputLine = {
      'label': '00588',
      'locale': 'en-US',
      'input_string': '2024-03-17T00:00:00Z',
      'options': {
        'timeZone': 'America/Los_Angeles',
        'dateStyle': 'full',
        'timeStyle': 'full',
        'dateTimeFormatType': 'atTime',
        'calendar': 'gregory',
      },
      'tz_offset_secs': -25200.0,
      'original_input': '2024-03-16T17:00-07:00[America/Los_Angeles]',
    };
    final outputLine = testDateTimeFmt(jsonEncode(inputLine));
    final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(decoded['result'], contains('Saturday, March 16, 2024'));
    expect(decoded['result'], contains('Pacific Daylight Time'));
  });

  testWithFormatting(
    'Check unsupported mixed dateStyle/timeStyle with with_era',
    () {
      final inputLine = {
        'label': 'mixed_era',
        'locale': 'en-US',
        'input_string': '2024-03-17T00:00:00Z',
        'options': {
          'dateStyle': 'short',
          'timeStyle': 'full',
          'yearStyle': 'with_era',
        },
        'tz_offset_secs': 0,
      };
      final outputLine = testDateTimeFmt(jsonEncode(inputLine));
      final decoded = jsonDecode(outputLine) as Map<String, dynamic>;
      expect(decoded['error_type'], 'unsupported');
    },
  );

  testWithFormatting('Check plural rules canonicalizes legacy locales', () {
    for (final (locale, sample, expected) in [
      ('tl', '1', 'one'),
      ('mo', '16', 'few'),
      ('iw', '2', 'two'),
    ]) {
      final inputLine = {
        'label': 'plural_$locale',
        'locale': locale,
        'type': 'cardinal',
        'sample': sample,
      };
      final decoded = jsonDecode(
        testPluralRules(jsonEncode(inputLine)),
      ) as Map<String, dynamic>;
      expect(decoded['result'], expected, reason: 'locale=$locale');
    }
  });

  testWithFormatting(
    'Check plural rules marks non-Modern native locales unsupported',
    () {
      for (final locale in ['kw', 'gv', 'sgs', 'ars']) {
        final inputLine = {
          'label': 'plural_unsupported_$locale',
          'locale': locale,
          'type': 'cardinal',
          'sample': '11',
        };
        final decoded = jsonDecode(
          testPluralRules(jsonEncode(inputLine)),
        ) as Map<String, dynamic>;
        expect(
          decoded['unsupported'],
          'unsupported_locale',
          reason: 'locale=$locale',
        );
      }
    },
    testOn: 'vm',
  );

  testWithFormatting('decimal format compact', () {
    final input = {
      'label': '0730',
      'locale': 'es-MX',
      'skeleton': 'compact-short unit-width-narrow @@',
      'input': '91827.3645',
      'options': {
        'notation': 'compact',
        'compactDisplay': 'short',
        'unitDisplay': 'narrow',
        'currencyDisplay': 'narrowSymbol',
        'maximumSignificantDigits': 2,
        'minimumSignificantDigits': 2,
      },
      'hexhash': '95514d4fd3ab3f2a24c86bb0e0f21c8f7ec57142',
    };
    final outputLine = testDecimalFormatWrapped(jsonEncode(input));
    final output = jsonDecode(outputLine) as Map<String, dynamic>;
    expect(output['result'], '92 k');
  }, skip: 'Failing for now');

  testWithFormatting('datetime format short', () {
    final input = {
      'label': '048',
      'locale': 'en',
      'input_string': '2000-01-01T00:00:00Z',
      'options': {
        'timeZone': 'Etc/GMT',
        'calendar': 'gregory',
        'zoneStyle': 'location',
        'skeleton': 'MdjmsVVVV',
        'semanticSkeleton': 'MDTZ',
        'semanticSkeletonLength': 'short',
      },
      'tz_offset_secs': 0,
      'original_input': '2000-01-01T00:00Z[Etc/GMT]',
      'hexhash': '3b045161836e839e3d19eefc37c1d6923ba63615',
    };
    final outputLine = testDateTimeFmt(jsonEncode(input));
    final output = jsonDecode(outputLine) as Map<String, dynamic>;
    print(
      DateTimeFormat.yearMonthDayTime(
        locale: Locale.parse(input['locale'] as String),
      ).format(DateTime.parse(input['input_string'] as String)),
    );
    expect(output['result'], '1/1, 12:00:00 AM GMT');
  }, skip: 'Failing for now');
}

@isTest
void testWithFormatting<T>(
  dynamic description,
  T Function() body, {
  String? testOn,
  Timeout? timeout,
  dynamic skip,
  dynamic tags,
  Map<String, dynamic>? onPlatform,
  int? retry,
}) {
  test(
    description,
    () => runZoned(body, zoneValues: {#test.allowFormatting: true}),
    testOn: testOn,
    timeout: timeout,
    skip: skip,
    tags: tags,
    onPlatform: onPlatform,
    retry: retry,
  );
}
