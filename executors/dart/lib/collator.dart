// The Collator used for the actual testing.

import 'dart:convert';

import 'package:intl4x/collation.dart';
// ignore: implementation_imports
import 'package:intl4x/src/ecma/ecma_native.dart'
    if (dart.library.js_interop) 'package:intl4x/src/ecma/ecma_web.dart';

String testCollation(String jsonEncoded) {
  final json = jsonDecode(jsonEncoded) as Map<String, dynamic>;
  // Global default locale
  final outputLine = <String, dynamic>{'label': json['label']};
  if (json.containsKey('rules')) {
    outputLine['error_type'] = 'unsupported';
    outputLine['unsupported'] = 'unsupported_options';
    outputLine['error_message'] = 'Rules are not supported';
    return jsonEncode(outputLine);
  }
  final localeString = json['locale'] as String? ?? 'en';
  if (localeString == 'root') {
    outputLine['error_type'] = 'unsupported';
    outputLine['unsupported'] = 'unsupported_options';
    outputLine['error_message'] = 'Locale `root` is unsupported';
    return jsonEncode(outputLine);
  }
  if (localeString.contains('-kr-')) {
    outputLine['error_type'] = 'unsupported';
    outputLine['unsupported'] = '-kr-';
    outputLine['error_message'] = 'Unsupported locale extension -kr-';
    return jsonEncode(outputLine);
  }
  if (!useBrowser && localeString.contains('co-search')) {
    outputLine['error_type'] = 'unsupported';
    outputLine['unsupported'] = 'co-search';
    outputLine['error_message'] =
        'Search collation tables are not included in native icu4x data';
    return jsonEncode(outputLine);
  }

  final Locale locale;
  try {
    locale = Locale.parse(localeString);
  } catch (error) {
    outputLine['error_type'] = 'unsupported';
    outputLine['unsupported'] = 'unsupported_locale';
    outputLine['error_message'] = error.toString();
    return jsonEncode(outputLine);
  }

  // Set up collator object with optional locale and testOptions.
  final s1 = json['s1'];
  final s2 = json['s2'];

  // Get options
  final ignorePunctuation = json['ignorePunctuation'] as bool? ?? false;
  final sensitivity = switch (json['strength']) {
    'primary' => Sensitivity.base,
    'secondary' => Sensitivity.accent,
    'tertiary' => Sensitivity.variant,
    null => null,
    String() => null,
    Object() => throw UnimplementedError('strength must be of type String?'),
  };
  final numeric = json.containsKey('numeric') ? true : null;
  final caseFirst = CaseFirst.values
      .where((value) => value.jsName == json['case_first'])
      .firstOrNull;
  final usage = localeString.contains('co-search') ? Usage.search : Usage.sort;
  final compareType = json['compare_type'] as String?;

  if (s1 == null || s2 == null) {
    outputLine.addAll({
      'error': 'Collator failed to get s1 and s2',
      's1': s1,
      's2': s2,
    });
  } else {
    try {
      final compared = Collation(
        locale: locale,
        usage: usage,
        ignorePunctuation: ignorePunctuation,
        sensitivity: sensitivity,
        numeric: numeric,
        caseFirst: caseFirst,
      ).compare(s1, s2);

      bool result;
      if (compareType == '=') {
        // Check for strict equality comparison
        result = compared == 0;
      } else if (compareType != null && compareType.startsWith('<')) {
        // Check results with different compare types
        result = compared < 0;
      } else {
        result = compared <= 0;
      }
      outputLine['result'] = result;

      if (result != true) {
        // Additional info for the comparison
        outputLine['compare'] = compared;
      }
    } catch (error, s) {
      outputLine.addAll({
        'error_message': error.toString(),
        'stack': s.toString(),
        'error': 'Collator compare failed',
        's1': s1,
        's2': s2,
      });
    }
  }
  return jsonEncode(outputLine);
}

// Copied from intl4x/lib/src/collation/collation_ecma.dart
extension on CaseFirst {
  /// The JavaScript-compatible string representation of the case first option.
  String get jsName => switch (this) {
    // Map the custom name 'localeDependent' to 'false'.
    CaseFirst.localeDependent => 'false',
    // All other cases implicitly use the enum's name (e.g., 'upper', 'lower').
    _ => name,
  };
}
