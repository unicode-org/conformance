//! Executor for the CLDR decimal formatting tests (`cldr_decimal_fmt`).
//!
//! The tests come from the CLDR decimal test data. The `style`, `notation`
//! and `compactDisplay` options select the formatter: `DecimalFormatter`,
//! `CompactDecimalFormatter` or the experimental `PercentFormatter`. ICU4X has
//! no scientific formatter, so the scientific tests are reported as
//! unsupported.

use fixed_decimal::{Decimal, SignedRoundingMode, UnsignedRoundingMode};
use icu::decimal::{CompactDecimalFormatter, DecimalFormatter};
use icu::experimental::dimension::percent::formatter::PercentFormatter;
use serde::Deserialize;
use serde_json::{json, Value};
use writeable::Writeable;

use super::compat::{pref, Locale};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DecimalFormatOptions {
    style: Option<String>,
    notation: Option<String>,
    compact_display: Option<String>,
    maximum_fraction_digits: Option<u8>,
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

// The ICU4X decimal and percent formatters show every digit of the value, so
// the executor rounds to maximumFractionDigits first and then drops trailing
// zeros, as the ICU default precision does.
fn round(value: &mut Decimal, options: &DecimalFormatOptions) -> Result<(), &'static str> {
    let Some(digits) = options.maximum_fraction_digits else {
        return Ok(());
    };
    let mode = match options.rounding_mode.as_deref() {
        None | Some("halfEven") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfEven),
        Some("halfExpand") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand),
        Some("halfTrunc") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfTrunc),
        Some("expand") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::Expand),
        Some("trunc") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::Trunc),
        Some("halfCeil") => SignedRoundingMode::HalfCeil,
        Some("halfFloor") => SignedRoundingMode::HalfFloor,
        Some("ceil") => SignedRoundingMode::Ceil,
        Some("floor") => SignedRoundingMode::Floor,
        Some(_) => return Err("roundingMode"),
    };
    value.round_with_mode(-i16::from(digits), mode);
    value.trim_end();
    Ok(())
}

// Formats a number given a locale and the CLDR format as options.
pub fn run_cldr_decimal_fmt_test(json_obj: &Value) -> Result<Value, String> {
    let label = json_obj["label"].as_str().unwrap();

    let options = serde_json::from_value::<DecimalFormatOptions>(json_obj["options"].clone());
    let options = match options {
        Ok(options) => options,
        Err(e) => return Ok(error(label, "bad options", e.to_string(), json_obj)),
    };

    let locale = json_obj["locale"].as_str().unwrap_or("und");
    let locale: Locale = match locale.parse() {
        Ok(locale) => locale,
        Err(e) => return Ok(error(label, "bad locale", e.to_string(), json_obj)),
    };

    let input = json_obj["input"].as_str().unwrap_or("");
    let mut value = match input.parse::<Decimal>() {
        Ok(value) => value,
        Err(e) => return Ok(error(label, "bad input", e.to_string(), json_obj)),
    };

    let style = options.style.as_deref().unwrap_or("decimal");
    let notation = options.notation.as_deref().unwrap_or("standard");
    let compact_display = options.compact_display.as_deref();
    if notation == "compact" {
        if options.maximum_fraction_digits.is_some() {
            return Ok(unsupported(
                label,
                "maximumFractionDigits with compact notation",
                json_obj,
            ));
        }
        if !matches!(options.rounding_mode.as_deref(), None | Some("halfEven")) {
            return Ok(unsupported(
                label,
                "roundingMode with compact notation",
                json_obj,
            ));
        }
    }

    let result = match (style, notation, compact_display) {
        ("decimal", "standard", None) => {
            if let Err(option) = round(&mut value, &options) {
                return Ok(unsupported(label, option, json_obj));
            }
            DecimalFormatter::try_new(pref!(&locale), Default::default())
                .map(|formatter| formatter.format(&value).write_to_string().into_owned())
        }
        ("decimal", "compact", None | Some("short")) => {
            CompactDecimalFormatter::try_new_short(pref!(&locale), Default::default())
                .map(|formatter| formatter.format(&value).write_to_string().into_owned())
        }
        ("decimal", "compact", Some("long")) => {
            CompactDecimalFormatter::try_new_long(pref!(&locale), Default::default())
                .map(|formatter| formatter.format(&value).write_to_string().into_owned())
        }
        ("percent", "standard", None) => {
            // PercentFormatter does not multiply by 100. multiply_pow10 also
            // shifts the leading zeros of the parsed value ("0.0" becomes
            // "000"), so they are dropped again.
            value.multiply_pow10(2);
            value.trim_start();
            if let Err(option) = round(&mut value, &options) {
                return Ok(unsupported(label, option, json_obj));
            }
            PercentFormatter::try_new(pref!(&locale), Default::default())
                .map(|formatter| formatter.format(&value).write_to_string().into_owned())
        }
        (_, "scientific", _) => {
            return Ok(unsupported(
                label,
                "scientific notation (ICU4X has no scientific formatter)",
                json_obj,
            ))
        }
        _ => {
            return Ok(unsupported(
                label,
                "this combination of style and notation",
                json_obj,
            ))
        }
    };

    match result {
        Ok(result) => Ok(json!({"label": label, "result": result})),
        Err(e) => Ok(error(label, "formatter", e.to_string(), json_obj)),
    }
}
