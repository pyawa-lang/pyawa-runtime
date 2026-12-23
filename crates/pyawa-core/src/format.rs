// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `format(value, spec)` 的**受测子集**：`FORMAT_WITH_SPEC` 的默认行为。
//!
//! 语法（照参照实现）：`[[fill]align][sign][z][#][0][width][grouping][.precision][type]`。
//! 消息与形状都是**实测**的（见 `tests/format_spec.rs` 的文件头）：
//!
//! ```text
//! format(42, '>5')      = '   42'
//! format(42, '05')      = '00042'        format(42, '#x')  = '0x2a'
//! format(42, '_b')      = '10_1010'      format(42, 'c')   = '*'
//! format(42, '=+8')     = '+     42'
//! format(3.14159, '.2f')= '3.14'         format(3.14159, 'e') = '3.141590e+00'
//! format(3.14159, '%')  = '314.159000%'  format(3.0, 'g')  = '3'
//! format('ab', '.1')    = 'a'            format('ab', '5') = 'ab   '
//! format(True, 'd')     = '1'            format(True, '')  = 'True'
//! format(None, '')      = 'None'
//! ```
//!
//! **未实现的**（如实报"未实现"，不猜）：`n` 的本地化（按 `d` 处理）、
//! `=` 之外的数值填充细节、`c` 之外的字符码。
//!
//! **任意精度**（`TS-45`）：整数走 [`format_big_int`]（`i64` 也走它——不再单开一条壳）。
//! 实测两处容易踩的：位数上限**管**十进制码、**不管**十六进制码；浮点码用在超大整数上
//! 先撞 `float()` 的溢出。

use crate::bigint::BigInt;

/// Rust `format!` 的动态精度在 `usize > u16::MAX` 时会 panic（`Argument::from_usize`）；超过就
/// 先按这个上限格式化，再把多出的位补零（double 的精确十进制有效位远小于 65535）。
const FLOAT_PRECISION_CAP: usize = u16::MAX as usize;

/// 解析后的格式规格。
#[derive(Clone, Copy, Debug, Default)]
pub struct Spec {
    /// 填充字符（默认空格）。
    pub fill: char,
    /// 是否显式给了填充字符（`x>5` 的 `x`；与默认空格区分，零填充只覆盖默认填充）。
    pub fill_explicit: bool,
    /// 对齐（`<`／`>`／`^`／`=`）。
    pub align: Option<char>,
    /// 符号（`+`／`-`／空格）。
    pub sign: Option<char>,
    /// `#`：进制前缀。
    pub alternate: bool,
    /// `z`：负零强制为 +0（round 52）。
    pub z: bool,
    /// `0`：用零填充（等价于 `fill='0'` ＋ `align='='`）。
    pub zero: bool,
    /// 最小宽度。
    pub width: Option<usize>,
    /// 整数部分分组符（`,` 或 `_`）。
    pub grouping: Option<char>,
    /// 小数部分分组符（精度之后出现的 `,` 或 `_`）。
    pub grouping_fraction: Option<char>,
    /// 精度（`.N`）。
    pub precision: Option<usize>,
    /// 类型码（最后一个字符）。
    pub ty: Option<char>,
}

/// 规格里带 `z`（负零强制）时的**实测**报错。
pub const NEGATIVE_ZERO_MESSAGE: &str =
    "Negative zero coercion (z) not allowed in integer format specifier";

/// 格式化失败：调用方按类别给出**实测**的消息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecError {
    /// 整数类型遇到 `z`（`format_outcome` 给出整数专用消息）。
    NegativeZero,
    /// 字符串类型遇到 `z`（round 52；消息与整数那条不同）。
    NegativeZeroString,
    /// 整数格式不允许精度（round 52；参照在 `z` 之前先报这句）。
    PrecisionNotAllowedInteger,
    /// 类型码不在本层实现的范围内（调用方报 `Unknown format code 'c' for object of type 'int'`）。
    UnknownCode(char),
    /// 这个写法本层还没实现（调用方如实报未实现，不猜语义）。
    NotImplemented,
    /// **整数转 double 溢出**（浮点码用在超大整数上）：调用点报实测的
    /// `OverflowError: int too large to convert to float`。
    FloatOverflow,
    /// **`c` 码的整数超出 C long**：调用点报实测的
    /// `OverflowError: Python int too large to convert to C long`。
    CharTooLarge,
    /// **`c` 码落在 Unicode 范围外**（含负数）：调用点报实测的
    /// `OverflowError: %c arg not in range(0x110000)`。
    CharOutOfRange,
    /// **十进制位数超过 `sys.get_int_max_str_digits()`**（`TS-45` ①）：
    /// 调用点报实测的那句 `ValueError`（消息里带当前上限，故由调用点拼）。
    DigitLimit,
    /// **宽度／精度超过 C `int` 上限**（round 49）：参照报
    /// `ValueError: Too many decimal digits in format string`。
    TooManyDigits,
    /// `.` 后既没有精度数字也没有分组符（参照：`Format specifier missing precision`）。
    MissingPrecision,
    /// 同时指定了 `,` 与 `_` 两种分组符。
    MixedGrouping,
    /// **同一分组符重复**（round 50）：参照报 `Cannot specify '{c}' with '{c}'.`。
    DuplicateGrouping(char),
    /// 分组符不允许用于该类型（分隔符、类型码；round 54）。
    GroupingWithType(char, char),
    /// `c` 码不允许的符号／`#`（消息原文；round 54）。
    CharFlag(&'static str),
    /// complex 不允许零填充（`format_outcome` 给出参照实测消息）。
    ComplexZeroPadding,
    /// complex 不允许 `=` 对齐（`format_outcome` 给出参照实测消息）。
    ComplexEqualsAlignment,
    /// 规格里有多余／非法字符（round 50：带上原规格，调用点拼上对象类型）。
    InvalidSpecifier(String),
}

/// **解析规格里的十进制数**（宽度／精度）：先按 `usize` 累加，超过 C `int` 上限或溢出
/// 都归 [`SpecError::TooManyDigits`]（round 49；对照 `format(float, '.%df' % (sys.maxsize+1))`
/// 的参照报错）。`chars` 由调用方保证全是 ASCII 数字。
fn parse_decimal(chars: &[char]) -> Result<usize, SpecError> {
    let mut value: usize = 0;
    for &character in chars {
        let digit = (character as u32).wrapping_sub('0' as u32) as usize;
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(digit))
            .ok_or(SpecError::TooManyDigits)?;
        if value > i32::MAX as usize {
            return Err(SpecError::TooManyDigits);
        }
    }
    Ok(value)
}

/// 解析规格字符串。
pub fn parse(text: &str) -> Result<Spec, SpecError> {
    let characters: Vec<char> = text.chars().collect();
    let mut index = 0usize;
    let mut spec = Spec {
        fill: ' ',
        ..Spec::default()
    };
    // `[[fill]align]`：fill 必须紧跟一个对齐字符
    if characters.len() >= 2 && matches!(characters[1], '<' | '>' | '^' | '=') {
        spec.fill = characters[0];
        spec.fill_explicit = true;
        spec.align = Some(characters[1]);
        index += 2;
    } else if let Some(first) = characters.first() {
        if matches!(first, '<' | '>' | '^' | '=') {
            spec.align = Some(*first);
            index += 1;
        }
    }
    // `[sign]`
    if let Some(character) = characters.get(index) {
        if matches!(character, '+' | '-' | ' ') {
            spec.sign = Some(*character);
            index += 1;
        }
    }
    // `[z]`（round 52：负零强制；真正的拒绝／强制在各类型格式化处）
    if characters.get(index) == Some(&'z') {
        spec.z = true;
        index += 1;
    }
    // `[#]`
    if characters.get(index) == Some(&'#') {
        spec.alternate = true;
        index += 1;
    }
    // `[0]`（round 52：显式给了 fill（如 `z>05`）时，紧跟的 `0` 是宽度的一部分，不是零填充）
    if !spec.fill_explicit && characters.get(index) == Some(&'0') {
        spec.zero = true;
        index += 1;
    }
    // `[width]`
    let width_start = index;
    while characters.get(index).is_some_and(|c| c.is_ascii_digit()) {
        index += 1;
    }
    if index > width_start {
        // **字符下标 → String**（round 46）：`characters` 是 `Vec<char>`，但 `text` 是字节
        // 串；前面有非 ASCII 填充字符（如 `\u2007<5`）时，字符下标不是合法字节边界 ⇒ 直接
        // `text[..]` 会 panic。数字段只含 ASCII，收集后解析即可。
        spec.width = Some(parse_decimal(&characters[width_start..index])?);
        // `0` 已经被当作零填充吃掉了；`05` 的 `5` 在这里
    }
    // `[grouping]`（整数部分，精度之前）
    if let Some(character) = characters.get(index) {
        if *character == ',' || *character == '_' {
            spec.grouping = Some(*character);
            index += 1;
            // **重复／混用分组符**（round 50）：紧跟的另一个分组符在参照里直接报
            // `Cannot specify ...`，不能落成类型码去报 `Unknown format code`。
            if let Some(next) = characters.get(index) {
                if *next == ',' || *next == '_' {
                    if Some(*next) == spec.grouping {
                        return Err(SpecError::DuplicateGrouping(*next));
                    }
                    return Err(SpecError::MixedGrouping);
                }
            }
        }
    }
    // `[.precision][grouping]`：精度数字可省，但省略时必须有小数分组符
    //（参照 `._f` 合法、`.f` 是 `Format specifier missing precision`）。
    if characters.get(index) == Some(&'.') {
        index += 1;
        let precision_start = index;
        while characters.get(index).is_some_and(|c| c.is_ascii_digit()) {
            index += 1;
        }
        if index > precision_start {
            // 同 width：精度数字也按 `characters` 收集，不能拿字符下标切 `text`。
            spec.precision = Some(parse_decimal(&characters[precision_start..index])?);
        } else if let Some(character) = characters.get(index) {
            if *character != ',' && *character != '_' {
                return Err(SpecError::MissingPrecision);
            }
        } else {
            return Err(SpecError::MissingPrecision);
        }
        if let Some(character) = characters.get(index) {
            if *character == ',' || *character == '_' {
                if spec.grouping.is_some_and(|before| before != *character) {
                    return Err(SpecError::MixedGrouping);
                }
                spec.grouping_fraction = Some(*character);
                index += 1;
                // 精度后的第二个分组符：**不同**才算混用（同字符参照当成类型码，
                // 例如 `.__` 报 `Unknown format code '_'`；不同字符如 `.,_f` 报混用）。
                if let Some(next) = characters.get(index) {
                    if (*next == ',' || *next == '_')
                        && Some(*next) != spec.grouping_fraction
                    {
                        return Err(SpecError::MixedGrouping);
                    }
                }
            }
        }
    }
    // `[type]`
    if let Some(character) = characters.get(index) {
        spec.ty = Some(*character);
        index += 1;
    }
    if index < characters.len() {
        return Err(SpecError::InvalidSpecifier(text.to_owned()));
    }
    Ok(spec)
}

/// 对齐后的最终文本。
///
/// `0`（`spec.zero`）等价于"填充 `0` ＋ **符号感知**对齐"（实测 `format(42, '05') = '00042'`、
/// `format(42, '=+8') = '+     42'`）。
///
/// **实测**：`0` 与**显式** `=` 对齐同时出现时，填充**仍是 `0`**
/// （`format(42, '=+040') = '+0000000000000000000000000000000000000042'`，
/// 与 `format(42, '040')` 同形）——早先这里要求 `align.is_none()`，把 `'=+040'` 填成了空格，
/// 是新加的夹具行（`'=+040'`）抓出来的。
pub(crate) fn pad(body: String, spec: &Spec, numeric: bool) -> String {
    let width = spec.width.unwrap_or(0);
    let length = body.chars().count();
    if length >= width {
        return body;
    }
    let missing = width - length;
    let fill = if spec.zero && !spec.fill_explicit {
        '0'
    } else {
        spec.fill
    };
    let align = spec.align.unwrap_or(if spec.zero {
        '='
    } else if numeric {
        '>'
    } else {
        '<'
    });
    match align {
        '<' => format!("{body}{}", fill.to_string().repeat(missing)),
        '>' => format!("{}{body}", fill.to_string().repeat(missing)),
        '^' => {
            let left = missing / 2;
            let right = missing - left;
            format!(
                "{}{body}{}",
                fill.to_string().repeat(left),
                fill.to_string().repeat(right)
            )
        }
        // `=`：填充插在符号／前缀之后（整数与浮点的"零填充"就是这个）
        _ => {
            let split = body
                .char_indices()
                .position(|(_, character)| {
                    !matches!(character, '+' | '-' | ' ' | '#' | '0' | 'x' | 'X' | 'o' | 'b')
                })
                .map(|position| position)
                .unwrap_or(body.len());
            let (head, tail) = body.split_at(split);
            format!("{head}{}{tail}", fill.to_string().repeat(missing))
        }
    }
}

/// `str` 的格式化（实测：默认左对齐，`.N` 截断）。
pub fn format_str(text: &str, spec: &Spec) -> Result<String, SpecError> {
    let mut body = match spec.precision {
        Some(precision) => text.chars().take(precision).collect::<String>(),
        None => text.to_owned(),
    };
    if spec.zero {
        body = pad(body, spec, false);
    }
    Ok(pad(body, spec, false))
}

/// 整数分组（`,` 每三位；`_` 在二进制／八进制／十六进制里每四位，十进制每三位——实测 `10_1010`）。
fn group(digits: &str, spec: &Spec, base: u32) -> String {
    let Some(separator) = spec.grouping else {
        return digits.to_owned();
    };
    if separator == ',' && base != 10 {
        return digits.to_owned();
    }
    let size = if base == 10 { 3 } else { 4 };
    let characters: Vec<char> = digits.chars().collect();
    let mut out: Vec<char> = Vec::new();
    for (index, character) in characters.iter().enumerate() {
        if index > 0 && (characters.len() - index) % size == 0 {
            out.push(separator);
        }
        out.push(*character);
    }
    out.into_iter().collect()
}

/// 浮点整数部分的分组（每 3 位；`.` 与 `_` 都允许）。
fn group_integer_digits(digits: &str, separator: Option<char>) -> String {
    let Some(separator) = separator else {
        return digits.to_owned();
    };
    let characters: Vec<char> = digits.chars().collect();
    let mut out: Vec<char> = Vec::new();
    for (index, character) in characters.iter().enumerate() {
        if index > 0 && (characters.len() - index) % 3 == 0 {
            out.push(separator);
        }
        out.push(*character);
    }
    out.into_iter().collect()
}

/// 浮点小数部分的分组（从小数点向右每 3 位）。
fn group_fraction_digits(digits: &str, separator: Option<char>) -> String {
    let Some(separator) = separator else {
        return digits.to_owned();
    };
    let characters: Vec<char> = digits.chars().collect();
    let mut out: Vec<char> = Vec::new();
    for (index, character) in characters.iter().enumerate() {
        if index > 0 && index % 3 == 0 {
            out.push(separator);
        }
        out.push(*character);
    }
    out.into_iter().collect()
}

/// 浮点正文是否只有 0（用于 `z` 的负零强制；`nan`／`inf` 不算零）。
fn zero_float_body(body: &str) -> bool {
    let mut saw_digit = false;
    for character in body.chars() {
        match character {
            '0' => saw_digit = true,
            '1'..='9' => return false,
            '.' | 'e' | 'E' | '+' | '-' | ',' | '_' => {}
            _ => return false,
        }
    }
    saw_digit
}

/// 浮点正文的分组、零填充与宽度对齐（符号、指数、`%` 都单独计数）。
fn finish_float(body: &str, positive_sign: &str, suffix: &str, spec: &Spec) -> String {
    let (mut negative, unsigned) = match body.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, body),
    };
    if spec.z && negative && zero_float_body(unsigned) {
        negative = false;
    }
    let sign = if negative { "-" } else { positive_sign };
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(index) => (&unsigned[..index], &unsigned[index..]),
        None => (unsigned, ""),
    };
    let (integer, fraction, has_dot) = match mantissa.find('.') {
        Some(index) => (&mantissa[..index], &mantissa[index + 1..], true),
        None => (mantissa, "", false),
    };
    let grouped_fraction = group_fraction_digits(fraction, spec.grouping_fraction);
    let fraction_part = if has_dot {
        format!(".{grouped_fraction}")
    } else {
        String::new()
    };
    let grouped_integer = group_integer_digits(integer, spec.grouping);
    let width = spec.width.unwrap_or(0);
    let special_zero = spec.zero && !spec.fill_explicit && matches!(spec.align, None | Some('='));
    if special_zero {
        let base_len = sign.chars().count()
            + grouped_integer.chars().count()
            + fraction_part.chars().count()
            + exponent.chars().count()
            + suffix.chars().count();
        if base_len >= width {
            return format!("{sign}{grouped_integer}{fraction_part}{exponent}{suffix}");
        }
        // 参照的零填充单位是"整数位"：补到显示长度首次 ≥ width；分组会在
        // 跨过分隔位时多出一个字符，因此输出可能略超 width（实测 022_.10_f）。
        let mut zeros = 0usize;
        loop {
            let padded_integer = format!("{}{integer}", "0".repeat(zeros));
            let grouped_padded = group_integer_digits(&padded_integer, spec.grouping);
            let length = sign.chars().count()
                + grouped_padded.chars().count()
                + fraction_part.chars().count()
                + exponent.chars().count()
                + suffix.chars().count();
            if length >= width {
                return format!("{sign}{grouped_padded}{fraction_part}{exponent}{suffix}");
            }
            zeros += 1;
        }
    }
    pad(
        format!("{sign}{grouped_integer}{fraction_part}{exponent}{suffix}"),
        spec,
        true,
    )
}

/// `int` 的格式化（**任意精度**，`TS-45`）。
///
/// `max_str_digits`：`0` ＝ 不限。**实测**：位数上限**管**十进制的 `format(x)`
/// （`format(10**5000)` 报 `ValueError`），**不管**十六进制（`format(10**5000, 'x')` 正常出）。
pub fn format_big_int(
    value: &BigInt,
    spec: &Spec,
    max_str_digits: u32,
) -> Result<String, SpecError> {
    // 浮点类型的码转给浮点那条（实测：`format(42, '.2f') = '42.00'`；
    // 超大整数先撞 `float()` 的溢出，消息与 `float(huge)` 同一条）
    match spec.ty {
        Some('f') | Some('F') | Some('e') | Some('E') | Some('g') | Some('G') | Some('%') => {
            let number = value.to_f64();
            if number.is_infinite() && !value.is_zero() {
                return Err(SpecError::FloatOverflow);
            }
            return format_float(number, spec);
        }
        _ => {}
    }
    // 分组符按类型校验（round 54；参照口径：`,` 只允许十进制，`_` 还允许二／八／十六进制；
    // `n`／`c`／`s` 与其他类型一律拒绝；分组错误先于类型码／精度／`z`）。
    if let Some(separator) = spec.grouping.or(spec.grouping_fraction) {
        let allowed = match spec.ty {
            None | Some('d') => true,
            Some('b') | Some('o') | Some('x') | Some('X') => separator == '_',
            _ => false,
        };
        if !allowed {
            return Err(SpecError::GroupingWithType(
                separator,
                spec.ty.unwrap_or('?'),
            ));
        }
    }
    // 无效类型码优先于精度／`z`；合法整数类型再拒绝精度与 `z`（round 52，参照实测）。
    if let Some(code) = spec.ty {
        if !matches!(code, 'd' | 'n' | 'b' | 'o' | 'x' | 'X' | 'c') {
            return Err(SpecError::UnknownCode(code));
        }
    }
    if spec.precision.is_some() {
        return Err(SpecError::PrecisionNotAllowedInteger);
    }
    if spec.z {
        return Err(SpecError::NegativeZero);
    }
    let negative = value.signum() < 0;
    let magnitude = value.abs();
    let (digits, prefix) = match spec.ty {
        None | Some('d') | Some('n') => {
            let digits = magnitude.to_decimal();
            if max_str_digits != 0 && digits.len() > max_str_digits as usize {
                return Err(SpecError::DigitLimit);
            }
            (digits, String::new())
        }
        Some('b') => (
            magnitude.to_radix(2),
            if spec.alternate { "0b".to_owned() } else { String::new() },
        ),
        Some('o') => (
            magnitude.to_radix(8),
            if spec.alternate { "0o".to_owned() } else { String::new() },
        ),
        Some('x') => (
            magnitude.to_radix(16),
            if spec.alternate { "0x".to_owned() } else { String::new() },
        ),
        Some('X') => (
            magnitude.to_radix(16).to_uppercase(),
            if spec.alternate { "0X".to_owned() } else { String::new() },
        ),
        Some('c') => {
            if spec.sign.is_some() {
                return Err(SpecError::CharFlag(
                    "Sign not allowed with integer format specifier 'c'",
                ));
            }
            if spec.alternate {
                return Err(SpecError::CharFlag(
                    "Alternate form (#) not allowed with integer format specifier 'c'",
                ));
            }
            // 实测：装不下 C long 报一条、装得下但落在 Unicode 外（含负数）报另一条
            let Some(small) = value.to_i64() else {
                return Err(SpecError::CharTooLarge);
            };
            if !(0..=0x10FFFF).contains(&small) {
                return Err(SpecError::CharOutOfRange);
            }
            let Some(character) = char::from_u32(small as u32) else {
                // 代理区（`0xD800..=0xDFFF`）在 Rust 的 `String` 里**表示不了** ⇒ 如实报未实现
                return Err(SpecError::NotImplemented);
            };
            (character.to_string(), String::new())
        }
        Some(other) => return Err(SpecError::UnknownCode(other)),
    };
    let base = match spec.ty {
        Some('b') => 2,
        Some('o') => 8,
        Some('x') | Some('X') => 16,
        _ => 10,
    };
    let digits = group(&digits, spec, base);
    let sign = if negative {
        "-"
    } else {
        match spec.sign {
            Some('+') => "+",
            Some(' ') => " ",
            _ => "",
        }
    };
    Ok(pad(format!("{sign}{prefix}{digits}"), spec, true))
}

/// 浮点的指数写法：参照实现补足两位指数并带符号（实测 `3.141590e+00`）。
fn exponent_text(text: &str, upper: bool) -> String {
    let marker = if upper { 'E' } else { 'e' };
    match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => {
            let (sign, digits) = if let Some(rest) = exponent.strip_prefix('-') {
                ("-", rest)
            } else {
                ("+", exponent)
            };
            let padded = if digits.len() < 2 {
                format!("0{digits}")
            } else {
                digits.to_owned()
            };
            format!("{mantissa}{marker}{sign}{padded}")
        }
        None => text.to_owned(),
    }
}

/// `float` 的格式化。
pub fn format_float(value: f64, spec: &Spec) -> Result<String, SpecError> {
    let precision = spec.precision;
    let upper = matches!(spec.ty, Some('F') | Some('E') | Some('G'));
    if spec.ty == Some('n') {
        if let Some(separator) = spec.grouping.or(spec.grouping_fraction) {
            return Err(SpecError::GroupingWithType(separator, 'n'));
        }
    }
    if !value.is_finite() {
        let body = if value.is_nan() {
            if upper { "NAN" } else { "nan" }.to_owned()
        } else if value.is_sign_negative() {
            if upper { "-INF" } else { "-inf" }.to_owned()
        } else if upper {
            "INF".to_owned()
        } else {
            "inf".to_owned()
        };
        let sign = if body.starts_with('-') {
            ""
        } else {
            match spec.sign {
                Some('+') => "+",
                Some(' ') => " ",
                _ => "",
            }
        };
        let suffix = if spec.ty == Some('%') { "%" } else { "" };
        return Ok(pad(format!("{sign}{body}{suffix}"), spec, true));
    }
    let mut suffix = String::new();
    let body = match spec.ty {
        None => {
            // 没有类型码：无精度时是最短往返（`repr` 的形态）；有精度时是"有效数字"
            // 的通用形态，指数阈值与 `g` 不同（如 `format(1234.56, '.4') == '1.235e+03'`）。
            match precision {
                Some(digits) => format_general_precision(value, digits, spec.alternate, false, true),
                None => repr_float(value),
            }
        }
        Some('f') | Some('F') => {
            let digits = precision.unwrap_or(6);
            let safe = digits.min(FLOAT_PRECISION_CAP);
            let mut text = format!("{value:.safe$}");
            if digits > safe {
                text.push_str(&"0".repeat(digits - safe));
            }
            if spec.alternate && !text.contains('.') {
                text.push('.');
            }
            text
        }
        Some('e') | Some('E') => {
            let digits = precision.unwrap_or(6);
            let safe = digits.min(FLOAT_PRECISION_CAP);
            let mut text = format!("{value:.safe$e}");
            if digits > safe {
                if let Some(index) = text.find(['e', 'E']) {
                    text.insert_str(index, &"0".repeat(digits - safe));
                }
            }
            if spec.alternate && !text.contains('.') {
                if let Some(index) = text.find(['e', 'E']) {
                    text.insert(index, '.');
                }
            }
            exponent_text(&text, upper)
        }
        Some('g') | Some('G') => {
            if !value.is_finite() {
                repr_float(value)
            } else {
                format_general_precision(
                    value,
                    precision.unwrap_or(6),
                    spec.alternate,
                    upper,
                    false,
                )
            }
        }
        Some('%') => {
            let digits = precision.unwrap_or(6);
            let safe = digits.min(FLOAT_PRECISION_CAP);
            let mut text = format!("{:.safe$}", value * 100.0);
            if digits > safe {
                text.push_str(&"0".repeat(digits - safe));
            }
            suffix.push('%');
            text
        }
        Some('n') => format_general_precision(
            value,
            precision.unwrap_or(6),
            spec.alternate,
            false,
            false,
        ),
        Some(other) => return Err(SpecError::UnknownCode(other)),
    };
    let positive_sign = match spec.sign {
        Some('+') => "+",
        Some(' ') => " ",
        _ => "",
    };
    Ok(finish_float(&body, positive_sign, &suffix, spec))
}

fn trim_fraction_zeros(text: &str) -> String {
    let Some(point) = text.find('.') else {
        return text.to_owned();
    };
    let bytes = text.as_bytes();
    let mut end = bytes.len();
    while end > point + 1 && bytes[end - 1] == b'0' {
        end -= 1;
    }
    if end == point + 1 {
        end = point;
    }
    text[..end].to_owned()
}

/// 通用（有效数字）浮点形态：`g` 与无类型精度共用。
///
/// `no_type` 的指数阈值比 `g` 早一位（`format(1234.56, '.4') == '1.235e+03'`），
/// 且定点整数结果补 `.0`；`g` 不补。`alternate`（`#`）保留有效位并强制小数点。
fn format_general_precision(
    value: f64,
    precision: usize,
    alternate: bool,
    upper: bool,
    no_type: bool,
) -> String {
    let digits = precision.max(1);
    let capped = digits.min(FLOAT_PRECISION_CAP);
    let scientific = format!("{value:.*e}", capped - 1);
    let (mantissa, exponent_text_part) = scientific.split_once('e').expect("科学计数法带 e");
    let exponent: i32 = exponent_text_part.parse().expect("指数是整数");
    let threshold = if no_type { digits as i64 - 1 } else { digits as i64 };
    if (exponent as i64) < -4 || (exponent as i64) >= threshold {
        let mut mantissa = mantissa.to_owned();
        if alternate {
            if !mantissa.contains('.') {
                mantissa.push('.');
            }
            if digits > capped {
                mantissa.push_str(&"0".repeat(digits - capped));
            }
        } else {
            mantissa = trim_fraction_zeros(&mantissa);
            if mantissa.ends_with('.') {
                mantissa.pop();
            }
        }
        exponent_text(&format!("{mantissa}e{exponent}"), upper)
    } else {
        let decimals = (digits as i64 - 1 - exponent as i64).max(0) as usize;
        let safe_decimals = decimals.min(FLOAT_PRECISION_CAP);
        let mut text = format!("{value:.safe_decimals$}");
        if alternate {
            if !text.contains('.') {
                text.push('.');
            }
            if decimals > safe_decimals {
                text.push_str(&"0".repeat(decimals - safe_decimals));
            }
        } else {
            text = trim_fraction_zeros(&text);
            if no_type && !text.contains('.') {
                text.push_str(".0");
            }
        }
        text
    }
}

/// 没有类型码时的浮点文本（`repr` 的形态，实测 `3.0` → `3.0`、`3.14159` → `3.14159`）。
pub fn repr_float(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_owned();
    }
    let text = format!("{value:?}");
    match text.split_once('e') {
        Some((mantissa, exponent)) => {
            let (sign, digits) = match exponent.as_bytes().first() {
                Some(b'-') => ('-', &exponent[1..]),
                Some(b'+') => ('+', &exponent[1..]),
                _ => ('+', exponent),
            };
            let padded = if digits.len() < 2 {
                format!("0{digits}")
            } else {
                digits.to_owned()
            };
            format!("{mantissa}e{sign}{padded}")
        }
        None => text,
    }
}
