import 'dart:convert';

import 'package:collection/collection.dart';
import 'package:intl4x/plural_rules.dart';

const _useBrowser = bool.fromEnvironment('dart.library.js_interop');

/// CLDR 49 Modern coverage languages and language-script tags, matching
/// `executors/rust`'s `is_locale_supported` check for ICU4X compiled data.
const _cldrModernLocales = {
  'af',
  'ak',
  'am',
  'ar',
  'as',
  'az',
  'az-Latn',
  'be',
  'bg',
  'bn',
  'bs',
  'bs-Latn',
  'ca',
  'chr',
  'cs',
  'cv',
  'cy',
  'da',
  'de',
  'dsb',
  'el',
  'en',
  'es',
  'et',
  'eu',
  'fa',
  'fi',
  'fil',
  'fr',
  'ga',
  'gd',
  'gl',
  'gu',
  'ha',
  'he',
  'hi',
  'hi-Latn',
  'hr',
  'hsb',
  'hu',
  'hy',
  'id',
  'ig',
  'is',
  'it',
  'ja',
  'jv',
  'ka',
  'kk',
  'kk-Arab',
  'kk-Cyrl',
  'km',
  'kn',
  'ko',
  'kok',
  'kok-Deva',
  'ky',
  'lo',
  'lt',
  'lv',
  'mk',
  'ml',
  'mn',
  'mr',
  'ms',
  'my',
  'ne',
  'nl',
  'nn',
  'no',
  'or',
  'pa',
  'pa-Guru',
  'pcm',
  'pl',
  'ps',
  'pt',
  'qu',
  'ro',
  'ru',
  'sd',
  'sd-Arab',
  'si',
  'sk',
  'sl',
  'so',
  'sq',
  'sr',
  'sr-Cyrl',
  'sr-Latn',
  'sv',
  'sw',
  'ta',
  'te',
  'th',
  'tk',
  'tr',
  'uk',
  'und',
  'ur',
  'uz',
  'uz-Latn',
  'vi',
  'yo',
  'yue',
  'yue-Hans',
  'yue-Hant',
  'zh',
  'zh-Hans',
  'zh-Hant',
  'zu',
};

bool _isNativeLocaleSupported(Locale locale) {
  final language = locale.language;
  if (_cldrModernLocales.contains(language)) return true;
  final script = locale.script;
  return script != null && _cldrModernLocales.contains('$language-$script');
}

/// Tests Intl Locale for plural rules.
///
/// This function translates the logic from the given JavaScript code,
/// using the `intl4x` package for `Intl.PluralRules` functionality.
String testPluralRules(String jsonEncoded) {
  final json = jsonDecode(jsonEncoded) as Map<String, dynamic>;

  final label = json['label'];
  final returnJson = {'label': label};

  var localeString = (json['locale'] as String).replaceAll('_', '-');
  if (localeString == 'root') {
    returnJson['warning'] = 'locale <root> replaced with <und>';
    localeString = 'und';
  }

  // Locale parsing
  final Locale locale;
  try {
    locale = Locale.parse(localeString).canonicalized;
  } catch (e) {
    returnJson.addAll({
      'error': 'unsupported',
      'unsupported': 'invalid_locale_format',
      'error_detail': {'locale': localeString, 'message': e.toString()},
    });
    return jsonEncode(returnJson);
  }

  if (!_useBrowser && !_isNativeLocaleSupported(locale)) {
    returnJson.addAll({
      'error': 'unsupported',
      'unsupported': 'unsupported_locale',
      'error_detail': {'locale': localeString},
    });
    return jsonEncode(returnJson);
  }

  num? sample;
  Digits? digits;
  if (json['sample'] != null) {
    final rawSample = json['sample'] as String;
    if (rawSample.contains('c')) {
      return jsonEncode({
        'label': label,
        'error': 'unsupported',
        'unsupported': 'unsupported compact number',
        'error_detail': {'unsupported sample': json['sample']},
      });
    }
    final decimalIndex = rawSample.indexOf('.');
    if (decimalIndex >= 0) {
      sample = double.tryParse(rawSample);
      final fractionDigits = rawSample.length - decimalIndex - 1;
      digits = Digits.withFractionDigits(
        minimum: fractionDigits,
        maximum: fractionDigits,
      );
    } else {
      sample = int.tryParse(rawSample);
    }

    if (sample == null) {
      returnJson['error'] = 'Invalid sample format';
      return jsonEncode(returnJson);
    }
  } else {
    returnJson['error'] = 'Incomplete test: no sample included';
    return jsonEncode(returnJson);
  }

  // PluralRulesOptions setup
  final typeString = json['type'] as String?;
  PluralType? pluralType;
  if (typeString != null) {
    pluralType = PluralType.values.firstWhereOrNull(
      (type) => typeString == type.name,
    );
    if (pluralType == null) {
      returnJson.addAll({
        'error': 'unsupported',
        'unsupported': 'unsupported_plural_type',
        'error_detail': {'type': typeString},
      });
      return jsonEncode(returnJson);
    }
  }

  final pluralRules = pluralType != null
      ? PluralRules(locale: locale, type: pluralType, digits: digits)
      : PluralRules(locale: locale, digits: digits);

  try {
    final result = pluralRules.select(
      sample,
      zero: 'zero',
      one: 'one',
      two: 'two',
      few: 'few',
      many: 'many',
      other: 'other',
    );
    returnJson['result'] = result;
  } catch (error) {
    returnJson['error'] = 'PLURAL RULES UNKNOWN ERROR: ${error.toString()}';
  }
  return jsonEncode(returnJson);
}
