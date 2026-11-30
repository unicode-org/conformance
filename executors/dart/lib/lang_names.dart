// ignore_for_file: experimental_member_use

import 'dart:convert';

import 'package:collection/collection.dart';
import 'package:intl4x/display_names.dart';
// ignore: implementation_imports
import 'package:intl4x/src/ecma/ecma_native.dart'
    if (dart.library.js_interop) 'package:intl4x/src/ecma/ecma_web.dart';

String testLangNames(String jsonEncoded) {
  final json = jsonDecode(jsonEncoded) as Map<String, dynamic>;

  final outputLine = <String, dynamic>{'label': json['label']};

  final Locale locale;
  try {
    if (json['locale_label'] case final String localeJson?) {
      locale = Locale.parse(localeJson.replaceAll('_', '-'));
    } else {
      locale = Locale.parse('en');
    }
  } catch (error) {
    outputLine.addAll({
      'error_detail': 'locale_label: $error',
      'error_type': 'unsupported',
      'unsupported': error.toString(),
      'error_retry': false, // Do not repeat
    });
    return jsonEncode(outputLine);
  }

  final languageLabel = (json['language_label'] as String).replaceAll('_', '-');
  if (languageLabel.contains('u-kr')) {
    outputLine.addAll({
      'error_type': 'unsupported',
      'unsupported': 'u-kr extension not supported',
      'error_retry': false, // Do not repeat
    });
    return jsonEncode(outputLine);
  }
  if (!useBrowser && RegExp(r'-[0-9a-zA-Z]-').hasMatch(languageLabel)) {
    outputLine.addAll({
      'error_type': 'unsupported',
      'unsupported':
          'Locale extensions are not supported in native DisplayNames',
      'error_retry': false, // Do not repeat
    });
    return jsonEncode(outputLine);
  }
  final languageDisplay = LanguageDisplay.values.firstWhereOrNull(
    (element) => element.name == json['languageDisplay'],
  );

  Locale languageLabelLocale;
  try {
    languageLabelLocale = Locale.parse(languageLabel);
  } catch (error) {
    // Something was not supported in this locale identifier
    outputLine.addAll({
      'error_type': 'unsupported',
      'unsupported': error.toString(),
      'error_detail': error.toString(),
      'error_retry': false, // Do not repeat
    });
    return jsonEncode(outputLine);
  }

  try {
    final displayNames = DisplayNames(
      locale: locale,
      languageDisplay: languageDisplay ?? LanguageDisplay.dialect,
    );
    final resultLangName = displayNames.ofLocale(languageLabelLocale);

    outputLine['result'] = resultLangName;
  } catch (error) {
    outputLine.addAll({
      'error_type': 'unsupported',
      'unsupported': error.toString(),
      'error_detail': error.toString(),
      'actual_options': {
        'languageDisplay': languageDisplay?.name,
        'locale_label': locale.toString(),
        'language_label': languageLabelLocale.toString(),
      },
      'error_retry': false, // Do not repeat
    });
  }
  return jsonEncode(outputLine);
}
