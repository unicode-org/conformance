//! Executor for currency formatting tests (`currency_fmt`).
//!
//! The tests come from the CLDR currency test data. The `currencyDisplay`,
//! `currencySign`, `notation` and `compactDisplay` options select one
//! `CurrencyFormatter` constructor.

use fixed_decimal::Decimal;
use icu::experimental::dimension::currency::formatter::{
    CurrencyFormatter, CurrencyFormatterPreferences,
};
use icu::experimental::dimension::currency::options::{CurrencyFormatterOptions, CurrencyUsage};
use icu::experimental::dimension::currency::CurrencyType;
use serde::Deserialize;
use serde_json::{json, Value};

use super::compat::Locale;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CurrencyFormatOptions {
    style: Option<String>,
    currency: Option<String>,
    currency_display: Option<String>,
    currency_sign: Option<String>,
    notation: Option<String>,
    compact_display: Option<String>,
    rounding_mode: Option<String>,
}

fn error(label: &str, error_type: &str, message: String, json_obj: &Value) -> Value {
    json!({
        "label": label,
        "error": message,
        "error_type": error_type,
        "error_detail": {
            "locale": json_obj["locale"],
            "input": json_obj["input"],
            "options": json_obj["options"],
        },
    })
}

fn unsupported(label: &str, message: &str, json_obj: &Value) -> Value {
    json!({
        "label": label,
        "unsupported": message,
        "error_type": "unsupported",
        "error_detail": {"options": json_obj["options"]},
    })
}

// Formats currency amounts given a locale, a currency and display options.
pub fn run_currency_fmt_test(json_obj: &Value) -> Result<Value, String> {
    let label = json_obj["label"].as_str().unwrap();

    let options = serde_json::from_value::<CurrencyFormatOptions>(json_obj["options"].clone());
    let options = match options {
        Ok(options) => options,
        Err(e) => return Ok(error(label, "bad options", e.to_string(), json_obj)),
    };

    let locale = json_obj["locale"].as_str().unwrap_or("und");
    let locale: Locale = match locale.parse() {
        Ok(locale) => locale,
        Err(e) => return Ok(error(label, "bad locale", e.to_string(), json_obj)),
    };
    let prefs: CurrencyFormatterPreferences = (&locale).into();

    let currency = options.currency.as_deref().unwrap_or("");
    let currency = match CurrencyType::try_from_str(currency) {
        Ok(currency) => currency,
        Err(e) => return Ok(error(label, "bad currency", format!("{e:?}"), json_obj)),
    };

    let input = json_obj["input"].as_str().unwrap_or("");
    let value = match input.parse::<Decimal>() {
        Ok(value) => value,
        Err(e) => return Ok(error(label, "bad input", e.to_string(), json_obj)),
    };

    if !matches!(options.style.as_deref(), None | Some("currency")) {
        return Ok(unsupported(label, "style", json_obj));
    }

    // CurrencyFormatter has no rounding-mode option and follows UTS #35's
    // default half-even rounding (ICU4X 2.4 rounds half-expand instead, so
    // tie rows surface as diffs rather than unsupported).
    if !matches!(options.rounding_mode.as_deref(), None | Some("halfEven")) {
        return Ok(unsupported(label, "roundingMode", json_obj));
    }

    let accounting = match options.currency_sign.as_deref() {
        None | Some("standard") => false,
        Some("accounting") => true,
        Some(_) => return Ok(unsupported(label, "currencySign", json_obj)),
    };
    let mut formatter_options = CurrencyFormatterOptions::default();
    if accounting {
        formatter_options.usage = CurrencyUsage::Accounting;
    }

    let notation = match (
        options.notation.as_deref(),
        options.compact_display.as_deref(),
    ) {
        (None | Some("standard"), _) => "standard",
        (Some("compact"), None | Some("short")) => "compact-short",
        (Some("compact"), Some("long")) => "compact-long",
        _ => return Ok(unsupported(label, "notation", json_obj)),
    };
    let display = options.currency_display.as_deref().unwrap_or("symbol");

    // Creates the formatter with the given constructor and formats the value.
    macro_rules! format_with {
        ($constructor:ident) => {
            CurrencyFormatter::$constructor(prefs, currency, formatter_options)
                .map(|formatter| formatter.format_fixed_decimal(&value).to_string())
        };
        // The constructors for the currency name take no options.
        ($constructor:ident, no_options) => {
            CurrencyFormatter::$constructor(prefs, currency)
                .map(|formatter| formatter.format_fixed_decimal(&value).to_string())
        };
    }

    let result = match (notation, display) {
        ("standard", "symbol") => format_with!(try_new_symbol),
        ("standard", "narrowSymbol") => format_with!(try_new_symbol_narrow),
        ("standard", "code") => format_with!(try_new_code),
        ("standard", "noCurrency") => format_with!(try_new_no_currency),
        ("compact-short", "symbol") => format_with!(try_new_compact_symbol),
        ("compact-short", "narrowSymbol") => format_with!(try_new_compact_symbol_narrow),
        ("compact-short", "code") => format_with!(try_new_compact_code),
        ("compact-long", "symbol") => format_with!(try_new_compact_long_symbol),
        ("compact-long", "narrowSymbol") => format_with!(try_new_compact_long_symbol_narrow),
        ("compact-long", "code") => format_with!(try_new_compact_long_code),
        // There is no accounting format with the currency name.
        (_, "name") if accounting => {
            return Ok(unsupported(
                label,
                "currencySign accounting with currencyDisplay name",
                json_obj,
            ))
        }
        ("standard", "name") => format_with!(try_new_name, no_options),
        ("compact-short", "name") => format_with!(try_new_compact_name, no_options),
        ("compact-long", "name") => format_with!(try_new_compact_long_name, no_options),
        _ => {
            return Ok(unsupported(
                label,
                "currencyDisplay with this notation",
                json_obj,
            ))
        }
    };

    match result {
        Ok(result) => Ok(json!({"label": label, "result": result})),
        Err(e) => Ok(error(label, "formatter", e.to_string(), json_obj)),
    }
}
