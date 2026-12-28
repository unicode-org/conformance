//! Executor provides tests for NumberFormat and DecimalFormat.

#[cfg(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1"))]
use fixed_decimal::FixedDecimal as Decimal;
#[cfg(not(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1")))]
use fixed_decimal::{Decimal, RoundingIncrement, SignedRoundingMode, UnsignedRoundingMode};
#[cfg(ver = "2.0-beta1")]
use fixed_decimal::{RoundingIncrement, RoundingMode};

use fixed_decimal::SignDisplay;
// TODO: use fixed_decimal::ScientificDecimal;

use super::compat::{langid_und, pref, unicode, Locale};
use icu::decimal::options;

#[cfg(not(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1")))]
use icu::decimal::{options::DecimalFormatterOptions, DecimalFormatter};
#[cfg(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1"))]
use icu::decimal::{
    options::FixedDecimalFormatterOptions as DecimalFormatterOptions,
    FixedDecimalFormatter as DecimalFormatter,
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use writeable::Writeable;

#[cfg(any(ver = "1.3", ver = "1.4"))]
use icu::compactdecimal::CompactDecimalFormatter;

#[cfg(any(
    ver = "1.5",
    ver = "2.0-beta1",
    ver = "2.0-beta2",
    ver = "2.0",
    ver = "2.1"
))]
use icu::experimental::compactdecimal::CompactDecimalFormatter;

#[cfg(not(any(
    ver = "1.3",
    ver = "1.4",
    ver = "1.5",
    ver = "2.0-beta1",
    ver = "2.0-beta2",
    ver = "2.0",
    ver = "2.1"
)))]
use icu::decimal::CompactDecimalFormatter;

#[cfg(not(any(
    ver = "1.3",
    ver = "1.4",
    ver = "1.5",
    ver = "2.0-beta1",
    ver = "2.0-beta2",
    ver = "2.0",
    ver = "2.1",
    ver = "2.2"
)))]
use icu::experimental::dimension::currency::{
    formatter::{CurrencyFormatter, CurrencyFormatterPreferences},
    options::{CurrencyFormatterOptions, CurrencyUsage},
    CurrencyType,
};

#[cfg(not(any(
    ver = "1.3",
    ver = "1.4",
    ver = "1.5",
    ver = "2.0-beta1",
    ver = "2.0-beta2",
    ver = "2.0",
    ver = "2.1",
    ver = "2.2"
)))]
use icu::experimental::dimension::percent::formatter::PercentFormatter;

// Support options - update when ICU4X adds support
static _SUPPORTED_OPTIONS: [&str; 6] = [
    "compactDisplay",
    "minimumIntegerDigits",
    "maximumIntegerDigits",
    "minimumFractionDigits",
    "maximumFractionDigits",
    "roundingMode",
];

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct NumberFormatOptions {
    compact_display: Option<String>,
    currency: Option<String>,
    currency_display: Option<String>,
    currency_sign: Option<String>,
    maximum_fraction_digits: Option<u8>,
    maximum_integer_digits: Option<u8>,
    maximum_significant_digits: Option<u8>,
    minimum_fraction_digits: Option<u8>,
    minimum_integer_digits: Option<u8>,
    minimum_significant_digits: Option<u8>,
    notation: Option<String>,
    numbering_system: Option<String>,
    rounding_mode: Option<String>,
    rounding_increment: Option<isize>,
    sign_display: Option<String>,
    style: Option<String>,
    unit: Option<String>,
    unit_display: Option<String>,
    use_grouping: Option<bool>,
    // unsupported options with special labels for conformance
    conformance_scale: Option<String>,
    conformance_decimal_always: Option<bool>,
}

// Runs decimal and number formatting given patterns or skeletons.
pub fn run_numberformat_test(json_obj: &Value) -> Result<Value, String> {
    let label = &json_obj["label"].as_str().unwrap();

    // Default locale if not specified.
    let mut langid: Locale = json_obj
        .get("locale")
        .map(|locale_name| locale_name.as_str().unwrap().parse().unwrap())
        .unwrap_or_else(|| langid_und().into());

    let input = &json_obj["input"].as_str().unwrap();

    // If there are unsupported values, return
    // "unsupported" rather than an error.
    let options = &json_obj["options"]; // This will be an array.

    let mut _unsupported_options: Vec<&str> = Vec::new();

    // If any option is not yet supported, should we report as UNSUPPORTED?
    let option_struct: NumberFormatOptions = serde_json::from_str(&options.to_string()).unwrap();
    let mut is_compact = false;
    let mut compact_type = "";
    let mut is_scientific = false;
    let mut _rounding_mode = "";
    let mut style = "";
    let mut unit = "";
    if option_struct.notation == Some(String::from("compact")) {
        is_compact = true;
    }
    if option_struct.compact_display.is_some() {
        compact_type = option_struct.compact_display.as_ref().unwrap();
    }
    if option_struct.notation == Some(String::from("scientific")) {
        is_scientific = true;
    }
    if option_struct.style.is_some() {
        style = option_struct.style.as_ref().unwrap();
    }
    if option_struct.unit.is_some() {
        unit = option_struct.unit.as_ref().unwrap();
    }
    if option_struct.rounding_mode.is_some() {
        _rounding_mode = option_struct.rounding_mode.as_ref().unwrap();
    }
    let mut options: DecimalFormatterOptions = Default::default();
    // TODO: Use options to call operations including pad and trunc with rounding.

    // !! A test. More options to consider!
    match option_struct.use_grouping {
        Some(true) => options.grouping_strategy = options::GroupingStrategy::Always.into(),
        Some(false) => options.grouping_strategy = options::GroupingStrategy::Never.into(),
        _ => options.grouping_strategy = options::GroupingStrategy::Auto.into(),
    }

    // --------------------------------------------------------------------------------

    // UNSUPPORTED THINGS.
    // This will change with new additions to ICU4X.
    #[cfg(any(
        ver = "1.3",
        ver = "1.4",
        ver = "1.5",
        ver = "2.0-beta1",
        ver = "2.0-beta2",
        ver = "2.0",
        ver = "2.1",
        ver = "2.2"
    ))]
    let style_unsupported = style == "unit" || style == "currency" || style == "percent";
    #[cfg(not(any(
        ver = "1.3",
        ver = "1.4",
        ver = "1.5",
        ver = "2.0-beta1",
        ver = "2.0-beta2",
        ver = "2.0",
        ver = "2.1",
        ver = "2.2"
    )))]
    let style_unsupported = style == "unit"
        || (style == "percent" && (is_compact || option_struct.use_grouping.is_some()));

    if style_unsupported
        || unit == "percent"
        || is_scientific
        || option_struct.minimum_significant_digits.is_some()
        || option_struct.maximum_significant_digits.is_some()
        || option_struct.conformance_scale.is_some()
        || option_struct.conformance_decimal_always.is_some()
        || (is_compact
            && style != "currency"
            && (option_struct.minimum_fraction_digits.is_some()
                || option_struct.maximum_fraction_digits.is_some()
                || option_struct.minimum_integer_digits.is_some()
                || option_struct.maximum_integer_digits.is_some()
                || !matches!(
                    option_struct.rounding_mode.as_deref(),
                    None | Some("halfEven")
                )
                || option_struct.sign_display.is_some()))
    {
        return Ok(json!({
            "label": label,
            "error_detail": {"style": style,
                             "unit": unit,
                             "scientific": is_scientific},
            "unsupported": "unit or style not implemented",
            "error_type": "unsupported",
        }));
    }
    // --------------------------------------------------------------------------------

    if let Some(numsys) = option_struct.numbering_system.as_ref() {
        langid
            .extensions
            .unicode
            .keywords
            .set(unicode::key!("nu"), numsys.parse().unwrap());
    }

    // Returns error if parsing the number string fails.
    let mut input_num = input.parse::<Decimal>().map_err(|e| e.to_string())?;

    #[cfg(not(any(
        ver = "1.3",
        ver = "1.4",
        ver = "1.5",
        ver = "2.0-beta1",
        ver = "2.0-beta2",
        ver = "2.0",
        ver = "2.1",
        ver = "2.2"
    )))]
    if style == "currency" {
        return run_currency_format(label, &langid, &option_struct, &input_num);
    }

    let result_string = if is_compact {
        // We saw compact!
        let cdf = super::try_or_return_error!(label, langid, {
            if compact_type == "short" {
                CompactDecimalFormatter::try_new_short(pref!(&langid), Default::default())
            } else {
                println!("#{:?}", "   LONG");
                CompactDecimalFormatter::try_new_long(pref!(&langid), Default::default())
            }
        });
        // input.parse().map_err(|e| e.to_string())?;

        let input_num = input.parse::<Decimal>().map_err(|e| e.to_string())?;
        #[cfg(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1"))]
        let formatted_cdf = cdf.format_fixed_decimal(input_num);
        #[cfg(any(ver = "2.0-beta2", ver = "2.0", ver = "2.1"))]
        let formatted_cdf = cdf.format_fixed_decimal(&input_num);
        #[cfg(not(any(
            ver = "1.3",
            ver = "1.4",
            ver = "1.5",
            ver = "2.0-beta1",
            ver = "2.0-beta2",
            ver = "2.0",
            ver = "2.1"
        )))]
        let formatted_cdf = cdf.format(&input_num);
        formatted_cdf.write_to_string().into_owned()
    // }
    // else if is_scientific {
    //     let mut sci_decimal = input.parse::<ScientificDecimal>().map_err(|e| e.to_string());
    //     // TEMPORARY
    } else {
        // PercentFormatter does not multiply by 100. multiply_pow10 also shifts
        // the leading zeros of the parsed value ("0.0" becomes "000"), so trim
        // leading zeros before rounding.
        #[cfg(not(any(
            ver = "1.3",
            ver = "1.4",
            ver = "1.5",
            ver = "2.0-beta1",
            ver = "2.0-beta2",
            ver = "2.0",
            ver = "2.1",
            ver = "2.2"
        )))]
        if style == "percent" {
            input_num.multiply_pow10(2);
            input_num.trim_start();
        }

        // Apply relevant options for digits.
        if let Some(x) = option_struct.maximum_fraction_digits {
            #[cfg(any(ver = "1.3", ver = "1.4", ver = "1.5"))]
            match option_struct.rounding_mode.as_deref() {
                Some("ceil") => input_num.ceil(-(x as i16)),
                Some("floor") => input_num.floor(-(x as i16)),
                Some("expand") => input_num.expand(-(x as i16)),
                Some("trunc") => input_num.trunc(-(x as i16)),
                Some("halfCeil") => input_num.half_ceil(-(x as i16)),
                Some("halfFloor") => input_num.half_floor(-(x as i16)),
                Some("halfExpand") => input_num.half_expand(-(x as i16)),
                Some("halfTrunc") => input_num.half_trunc(-(x as i16)),
                Some("halfEven") => input_num.half_even(-(x as i16)),
                _ => input_num.half_even(-(x as i16)),
            };
            #[cfg(not(any(ver = "1.3", ver = "1.4", ver = "1.5")))]
            input_num.round_with_mode_and_increment(
                -(x as i16),
                #[cfg(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1"))]
                match option_struct.rounding_mode.as_deref() {
                    Some("ceil") => RoundingMode::Ceil,
                    Some("floor") => RoundingMode::Floor,
                    Some("expand") => RoundingMode::Expand,
                    Some("trunc") => RoundingMode::Trunc,
                    Some("halfCeil") => RoundingMode::HalfCeil,
                    Some("halfFloor") => RoundingMode::HalfFloor,
                    Some("halfExpand") => RoundingMode::HalfExpand,
                    Some("halfTrunc") => RoundingMode::HalfTrunc,
                    Some("halfEven") => RoundingMode::HalfEven,
                    Some("halfOdd") | Some("unnecessary") => {
                        return Ok(json!({
                            "label": label,
                            "error_detail": option_struct.rounding_mode,
                            "unsupported": "roundingMode",
                            "error_type": "unsupported",
                        }));
                    }
                    _ => RoundingMode::HalfEven,
                },
                #[cfg(not(any(ver = "1.3", ver = "1.4", ver = "1.5", ver = "2.0-beta1")))]
                match option_struct.rounding_mode.as_deref() {
                    Some("ceil") => SignedRoundingMode::Ceil,
                    Some("floor") => SignedRoundingMode::Floor,
                    Some("expand") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::Expand),
                    Some("trunc") => SignedRoundingMode::Unsigned(UnsignedRoundingMode::Trunc),
                    Some("halfCeil") => SignedRoundingMode::HalfCeil,
                    Some("halfFloor") => SignedRoundingMode::HalfFloor,
                    Some("halfExpand") => {
                        SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand)
                    }
                    Some("halfTrunc") => {
                        SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfTrunc)
                    }
                    Some("halfEven") => {
                        SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfEven)
                    }
                    Some("halfOdd") | Some("unnecessary") => {
                        return Ok(json!({
                            "label": label,
                            "error_detail": option_struct.rounding_mode,
                            "unsupported": "roundingMode",
                            "error_type": "unsupported",
                        }));
                    }
                    _ => SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfEven),
                },
                match option_struct.rounding_increment.as_ref() {
                    Some(2) => RoundingIncrement::MultiplesOf2,
                    Some(5) => RoundingIncrement::MultiplesOf5,
                    Some(25) => RoundingIncrement::MultiplesOf25,
                    Some(1) | None => RoundingIncrement::MultiplesOf1,
                    _ => {
                        return Ok(json!({
                            "label": label,
                            "error_detail": option_struct.rounding_increment,
                            "error_type": "bad rounding increment",
                        }));
                    }
                },
            );
            input_num.trim_end();
        }
        if let Some(x) = option_struct.minimum_fraction_digits {
            input_num.pad_end(-(x as i16));
        }
        if let Some(x) = option_struct.maximum_integer_digits {
            input_num.set_max_position(x as i16);
            input_num.trim_start();
        }
        if let Some(x) = option_struct.minimum_integer_digits {
            input_num.pad_start(x as i16);
        }

        let sign_display = match option_struct.sign_display.as_deref() {
            Some("auto") => Some(SignDisplay::Auto),
            Some("never") => Some(SignDisplay::Never),
            Some("always") => Some(SignDisplay::Always),
            Some("exceptZero") => Some(SignDisplay::ExceptZero),
            Some("negative") => Some(SignDisplay::Negative),
            _ => None,
        };
        if let Some(sign_display) = sign_display {
            input_num.apply_sign_display(sign_display);
        }

        // Apply the options and get formatted string.
        #[cfg(not(any(
            ver = "1.3",
            ver = "1.4",
            ver = "1.5",
            ver = "2.0-beta1",
            ver = "2.0-beta2",
            ver = "2.0",
            ver = "2.1",
            ver = "2.2"
        )))]
        if style == "percent" {
            let pf = super::try_or_return_error!(label, langid, {
                PercentFormatter::try_new(pref!(&langid), Default::default())
            });
            pf.format(&input_num).write_to_string().into_owned()
        } else {
            let fdf = super::try_or_return_error!(label, langid, {
                DecimalFormatter::try_new(pref!(&langid), options.clone())
            });
            fdf.format_to_string(&input_num)
        }
        #[cfg(any(
            ver = "1.3",
            ver = "1.4",
            ver = "1.5",
            ver = "2.0-beta1",
            ver = "2.0-beta2",
            ver = "2.0",
            ver = "2.1",
            ver = "2.2"
        ))]
        {
            let fdf = super::try_or_return_error!(label, langid, {
                DecimalFormatter::try_new(pref!(&langid), options.clone())
            });
            fdf.format_to_string(&input_num)
        }
    };

    // Result to stdout.
    Ok(json!({
        "label": label,
        "result": result_string,
        "actual_options": format!("{option_struct:?}, {options:?}"),
    }))
}

#[cfg(not(any(
    ver = "1.3",
    ver = "1.4",
    ver = "1.5",
    ver = "2.0-beta1",
    ver = "2.0-beta2",
    ver = "2.0",
    ver = "2.1",
    ver = "2.2"
)))]
fn run_currency_format(
    label: &str,
    langid: &Locale,
    option_struct: &NumberFormatOptions,
    input_num: &Decimal,
) -> Result<Value, String> {
    if option_struct.minimum_fraction_digits.is_some()
        || option_struct.maximum_fraction_digits.is_some()
        || option_struct.minimum_integer_digits.is_some()
        || option_struct.maximum_integer_digits.is_some()
        || option_struct.rounding_increment.is_some()
        || option_struct.use_grouping.is_some()
        || option_struct.sign_display.is_some()
        || !matches!(
            option_struct.rounding_mode.as_deref(),
            None | Some("halfEven")
        )
    {
        return Ok(json!({
            "label": label,
            "error_detail": format!("{option_struct:?}"),
            "unsupported": "currency option not implemented",
            "error_type": "unsupported",
        }));
    }

    let currency = option_struct.currency.as_deref().unwrap_or("");
    let currency = match CurrencyType::try_from_str(currency) {
        Ok(currency) => currency,
        Err(e) => {
            return Ok(json!({
                "label": label,
                "error": format!("{e:?}"),
                "error_type": "bad currency",
                "error_detail": format!("{option_struct:?}"),
            }));
        }
    };

    let accounting = match option_struct.currency_sign.as_deref() {
        None | Some("standard") => false,
        Some("accounting") => true,
        Some(_) => {
            return Ok(json!({
                "label": label,
                "unsupported": "currencySign",
                "error_type": "unsupported",
                "error_detail": format!("{option_struct:?}"),
            }));
        }
    };
    let mut formatter_options = CurrencyFormatterOptions::default();
    if accounting {
        formatter_options.usage = CurrencyUsage::Accounting;
    }

    let notation = match (
        option_struct.notation.as_deref(),
        option_struct.compact_display.as_deref(),
    ) {
        (None | Some("standard"), _) => "standard",
        (Some("compact"), None | Some("short")) => "compact-short",
        (Some("compact"), Some("long")) => "compact-long",
        _ => {
            return Ok(json!({
                "label": label,
                "unsupported": "notation",
                "error_type": "unsupported",
                "error_detail": format!("{option_struct:?}"),
            }));
        }
    };
    let display = option_struct
        .currency_display
        .as_deref()
        .unwrap_or("symbol");
    let prefs: CurrencyFormatterPreferences = langid.into();

    macro_rules! format_with {
        ($constructor:ident) => {
            CurrencyFormatter::$constructor(prefs, currency, formatter_options)
                .map(|formatter| formatter.format_fixed_decimal(input_num).to_string())
        };
        ($constructor:ident, no_options) => {
            CurrencyFormatter::$constructor(prefs, currency)
                .map(|formatter| formatter.format_fixed_decimal(input_num).to_string())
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
        (_, "name") if accounting => {
            return Ok(json!({
                "label": label,
                "unsupported": "currencySign accounting with currencyDisplay name",
                "error_type": "unsupported",
                "error_detail": format!("{option_struct:?}"),
            }));
        }
        ("standard", "name") => format_with!(try_new_name, no_options),
        ("compact-short", "name") => format_with!(try_new_compact_name, no_options),
        ("compact-long", "name") => format_with!(try_new_compact_long_name, no_options),
        _ => {
            return Ok(json!({
                "label": label,
                "unsupported": "currencyDisplay with this notation",
                "error_type": "unsupported",
                "error_detail": format!("{option_struct:?}"),
            }));
        }
    };

    let result_string = super::try_or_return_error!(label, langid, result);
    Ok(json!({
        "label": label,
        "result": result_string,
        "actual_options": format!("{option_struct:?}"),
    }))
}
