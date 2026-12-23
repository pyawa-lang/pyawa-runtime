// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! **`int` 族** —— 从 `builtin_objects.rs` **原样搬来** ✓（纯移动 ✓、零逻辑改动 ✓）。
//!
//! * 派发表 `int_method_native` **不搬** ✓（族之间的粘合层 ✓）；
//! * 仍在原处的被引用项：`bytes_getattr`、`digit_limit_message`、`parse_decimal` ✓；
//! * `use` 块照抄原文件 ✓（`cargo fix` 随后删多余的 ✓），缺失项由自愈循环补 ✓。

use crate::HotId;
use crate::bigint::IntValue;
use crate::builtin_objects::{BuiltinFunctionObject, Decimal, IntObject, MethodObject, NativeFn};
use crate::executor::{attribute_lookup, call_callable, Attribute, ExecError};
use core::ptr::NonNull;
use crate::header::Header;
use crate::instance::Instance;
use crate::builtin_objects::{digit_limit_message, parse_decimal};


/// **`__int__`／`__index__`** ✓（第 722 轮 ✓）：`int(x)` 对**非内建数**要落到这两个协议上 ✓
/// —— `Lib/ipaddress.py:1279` 的 `int(self)` 与 `:1537` 的 `packed = int(self.network_address)`
/// 正是它 ✗（`_BaseAddress.__int__` ✓；先前一律报
/// `int() argument must be ... not 'IPv4Address'` ✗ ⇒ 把 `ipaddress` ⇒ `urllib.parse`
/// ⇒ `email.utils` 这一串压在下面 ✓）。
///
/// 返回 `None` ＝ 两个协议都**没定义** ✓（调用方走后面既有的字符串／报错那条路 ✓）。
fn dunder_int_value(
    instance: &Instance,
    object: NonNull<Header>,
) -> Result<Option<IntValue>, ExecError> {
    for name in ["__int__", "__index__"] {
        let found = match attribute_lookup(instance, object, name) {
            Ok(found) => found,
            Err(error) => {
                crate::executor::runtime::discard_error(instance, &error);
                continue;
            }
        };
        let (callable, this, owned) = match found {
            Attribute::Method { function, this } => (function, this, false),
            Attribute::Value(method) => (method, object, false),
            // `Owned` 是本函数拿到的新引用 ⇒ 调用完要还 ✓（`Method`／`Value` 是借的 ✓）。
            Attribute::Owned(method) => (method, object, true),
        };
        let result = call_callable(instance, callable, Some(this), Vec::new(), Vec::new(), 0);
        if owned {
            // SAFETY: 这是上面刚拿到的新引用 ✓。
            unsafe { instance.release_object(callable.as_ptr()) };
        }
        let result = result?;
        let value = instance.int_of(result);
        // SAFETY: result 是本次调用返回的新引用 ✓。
        unsafe { instance.release_object(result.as_ptr()) };
        return match value {
            Some(value) => Ok(Some(value)),
            None => Err(instance.raise_builtin_error(
                "TypeError",
                &format!("{name} returned non-int"),
            )),
        };
    }
    Ok(None)
}


/// `int.bit_count()` ✓（第 352 轮）：**绝对值里 1 的个数** ✓（负数按绝对值 ✓ —— 照参照：
/// `(-1).bit_count()` ⇒ `1` ✓）。
pub(crate) fn int_bit_count_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = bound else {
        return Err(instance.raise_builtin_error("TypeError", "bit_count 缺少 self"));
    };
    let Some(value) = instance.int_of(owner) else {
        return Err(instance.raise_builtin_error("TypeError", "bit_count 缺少整数"));
    };
    let count = value.to_bigint().abs().count_ones();
    Ok(instance.new_int(count as i64))
}

/// **`int.bit_length` 的类型级描述符**（第 406 轮 ✓）：`_pydecimal.py:5648` 的
/// `_nbits = int.bit_length` 是**导入期**取用 ✓ ⇒ 类型字典里要有这个名字 ✓。
/// 类型字典取到的是**未绑定**的原生函数 ✓ ⇒ 调用时接收者就是**第一个实参** ✓
///（与 `int.from_bytes` 那类静态用法不同：它是描述符语义 ✓）。
pub(crate) fn int_bit_length_descriptor(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = args.first().copied() else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'bit_length' of 'int' object needs an argument",
        ));
    };
    int_bit_length_native(instance, Some(owner), &args[1..], &[])
}

/// **`str` 的方法面**（第 143 轮）：照 `bytes_getattr` 的同一套路 ✓（返回**绑定**的
/// `builtin_function_or_method` ✓，`self` 就是那个字符串 ✓）。
/// **`int` 的方法面** ✓（第 195 轮新建 ✓）：先接 `to_bytes` ✓ 与 `bit_length` ✓ ——
/// `Lib/importlib/_bootstrap_external.py` 一带要 `to_bytes` ✓。
pub unsafe fn int_getattr(
    ptr: *mut Header,
    name: &str,
    instance: &Instance,
) -> Option<NonNull<Header>> {
    // **数值属性面**（round 47，`test_bool.test_real_and_imag` 钉住）：`int`（含 `bool`）
    // 的 `.real`／`.imag`／`.numerator`／`.denominator` ✓ —— 参照：`(1).real == 1`（int 本体）、
    // `imag == 0`、`numerator == 1`、`denominator == 1`；`True.real` 是 **int 1**（不是 True）✓。
    match name {
        "real" | "numerator" => {
            // `bool` 要换成 int 本体；`int`（含大整数）直接回本体那份 ✓。
            if unsafe { &*ptr }.ty() == instance.singletons().bool_type() {
                let value = i64::from(unsafe { &*ptr.cast::<crate::builtin_objects::BoolObject>() }.value);
                return Some(instance.new_int(value));
            }
            // SAFETY: 方法面由类型持有；这里交出新引用。
            unsafe { instance.incref_object(ptr) };
            return Some(unsafe { core::ptr::NonNull::new_unchecked(ptr) });
        }
        "imag" => return Some(instance.new_int(0)),
        "denominator" => return Some(instance.new_int(1)),
        _ => {}
    }
    let handler: NativeFn = match name {
        // **`int.__index__`／`__int__`**（round 91）：`Lib/_pyio.py` 的 `read(size)`／`seek(pos)`
        // 直接取 `size.__index__`（**不走 `operator.index`**）✗ ⇒ int 实例没这个属性就
        // `TypeError: -1 is not an integer` ✗（`test_bufio` 的 `_pyio` 两条踩到 ✓）。
        // 返回**绑定方法**（不是值本身 ✗ —— 否则 `x.__index__()` 报 `'int' object is not callable` ✓）；
        // 参照语义：`int.__index__()` 返回自身；`bool.__index__()` 返回 **int** ✓。
        "__index__" | "__int__" => int_index_native,
        "to_bytes" => int_to_bytes_native,
        "bit_length" => int_bit_length_native,
        // **第 352 轮补**：`int.bit_count` ✓（`Lib/` 与测试里常用 ✓）。
        "bit_count" => int_bit_count_native,
        "is_integer" => int_is_integer_native,
        "as_integer_ratio" => int_as_integer_ratio_native,
        "__sizeof__" => int_sizeof_native,
        "conjugate" => int_conjugate_native,
        _ => return None,
    };
    let owner = unsafe { NonNull::new_unchecked(ptr) };
    let method_type = instance.hot_type(HotId::BuiltinFunctionOrMethod)
        .expect("引导期已登记");
    let native = instance.alloc(BuiltinFunctionObject::new(
        method_type,
        "int",
        core::cell::Cell::new(handler),
    ));
    let native_raw = native.into_raw().cast::<Header>();
    // SAFETY: 方法对象要自己那份 self（`OM-16`）。
    unsafe { instance.incref_object(ptr) };
    let bound = instance.alloc(MethodObject::new(
        instance.hot_type(HotId::Method).expect("method 已登记"),
        native_raw,
        owner,
    ));
    Some(bound.into_raw().cast::<Header>())
}

/// `int.to_bytes(length=1, byteorder='big', *, signed=False)` ✓：任意精度、二进制补码与关键字
/// （round 51：先前只认 `i64`／只收位置参数 ⇒ 大整数 pickle 在 `encode_long` 处报
/// "descriptor needs an int"／"to_bytes() missing byteorder"）。
pub(crate) fn int_to_bytes_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = bound else {
        return Err(instance.raise_builtin_error("TypeError", "descriptor needs an int"));
    };
    let Some(value) = instance.int_of(owner) else {
        return Err(instance.raise_builtin_error("TypeError", "descriptor needs an int"));
    };
    if args.len() > 2 {
        return Err(instance.raise_builtin_error(
            "TypeError",
            &format!(
                "to_bytes() takes at most 2 positional arguments ({} given)",
                args.len()
            ),
        ));
    }
    let mut length_object = args.first().copied();
    let mut order_object = args.get(1).copied();
    let mut signed = false;
    for (key, value_object) in kwargs {
        match instance.text_of(*key) {
            Some("length") => {
                if length_object.is_some() {
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        "argument for to_bytes() given by name ('length') and position (1)",
                    ));
                }
                length_object = Some(*value_object);
            }
            Some("byteorder") => {
                if order_object.is_some() {
                    return Err(instance.raise_builtin_error(
                        "TypeError",
                        "argument for to_bytes() given by name ('byteorder') and position (2)",
                    ));
                }
                order_object = Some(*value_object);
            }
            Some("signed") => {
                signed = !matches!(instance.int_value(*value_object), Some(0))
                    && instance.type_of(*value_object) != instance.singletons().none_type();
            }
            Some(other) => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("to_bytes() got an unexpected keyword argument '{other}'"),
                ))
            }
            None => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "to_bytes() keywords must be strings",
                ))
            }
        }
    }
    let length = match length_object {
        Some(object) => instance.int_value(object).ok_or_else(|| {
            let name = instance.type_name(instance.type_of(object));
            instance.raise_builtin_error(
                "TypeError",
                &format!("'{name}' object cannot be interpreted as an integer"),
            )
        })?,
        None => 1,
    };
    let order = match order_object {
        Some(object) => instance.text_of(object).ok_or_else(|| {
            let name = instance.type_name(instance.type_of(object));
            instance.raise_builtin_error(
                "TypeError",
                &format!("to_bytes() argument 'byteorder' must be str, not {name}"),
            )
        })?,
        None => "big",
    };
    let big_endian = match order {
        "big" => true,
        "little" => false,
        _ => {
            return Err(instance.raise_builtin_error(
                "ValueError",
                "byteorder must be either 'little' or 'big'",
            ))
        }
    };
    if length < 0 {
        return Err(instance.raise_builtin_error("ValueError", "length argument must be non-negative"));
    }
    let big = value.to_bigint();
    if !signed && big.signum() < 0 {
        return Err(instance.raise_builtin_error(
            "OverflowError",
            "can't convert negative int to unsigned",
        ));
    }
    let length_bits = (length as u64).saturating_mul(8);
    let write_bytes = |number: &crate::bigint::BigInt| -> Vec<u8> {
        let mut bytes = vec![0u8; length as usize];
        for index in 0..length as usize {
            let position = if big_endian { length as usize - 1 - index } else { index };
            bytes[position] = (number.top_bits_u64((index as u64) * 8) & 0xFF) as u8;
        }
        bytes
    };
    if signed && big.signum() < 0 {
        if length == 0 {
            return Err(instance.raise_builtin_error("OverflowError", "int too big to convert"));
        }
        let modulus = crate::bigint::BigInt::from_u64(1)
            .shl(length_bits)
            .ok_or_else(|| instance.raise_builtin_error("OverflowError", "int too big to convert"))?;
        let encoded = modulus.add(&big);
        if encoded.signum() < 0 || encoded.bit_length() != length_bits {
            return Err(instance.raise_builtin_error("OverflowError", "int too big to convert"));
        }
        return Ok(instance.new_bytes(&write_bytes(&encoded)));
    }
    let fits = if signed {
        big.bit_length() < length_bits || (length == 0 && big.is_zero())
    } else {
        big.bit_length() <= length_bits
    };
    if !fits {
        return Err(instance.raise_builtin_error("OverflowError", "int too big to convert"));
    }
    Ok(instance.new_bytes(&write_bytes(&big)))
}

/// `int.__index__()`／`int.__int__()`（round 91）：`int` 返回自身（`bool` 返回 int）。
/// `int.from_bytes` 的实现在 `int_from_bytes.rs`（round 54）。
pub(crate) fn int_index_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let value = match bound {
        Some(value) => value,
        None => match args.first() {
            Some(value) => *value,
            None => {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "descriptor '__index__' of 'int' object needs an argument",
                ))
            }
        },
    };
    if instance.type_of(value) == instance.singletons().bool_type() {
        let raw = i64::from(unsafe { &*value.as_ptr().cast::<crate::builtin_objects::BoolObject>() }.value);
        return Ok(instance.new_int(raw));
    }
    Ok(instance.retain(value))
}

/// `int.conjugate()` ✓（round 47）：返回本体（`bool` ⇒ **int** 本体，参照 ✓）。
pub(crate) fn int_conjugate_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(this) = bound else {
        return Err(instance.raise_builtin_error("TypeError", "descriptor needs an argument"));
    };
    if unsafe { this.as_ref() }.ty() == instance.singletons().bool_type() {
        let value = i64::from(unsafe { &*this.as_ptr().cast::<crate::builtin_objects::BoolObject>() }.value);
        return Ok(instance.new_int(value));
    }
    Ok(instance.retain(this))
}

/// **`int.__new__`** 的显式入口 ✓（round 48）：参照的 `int.__new__` 是 **int 自己的 `tp_new`** ✓，
/// 所以 `int.__new__(bool, 0)` ⇒ `TypeError: int.__new__(bool) is not safe, use bool.__new__()` ✓。
/// 本层先前**没有**在 `int` 类型上登记 `__new__` ⇒ 属性通道落到元类型的默认实现 ✗
/// （`test_bool.test_subclass` 的第二条断言）。这里按参照的调用形状收：
/// 第一个实参是类型 ⇒ 它就是 `cls`；否则 `cls` 取 `int` ✓。
pub(crate) fn int_dunder_new_native(
    instance: &Instance,
    _bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let int_type = instance.hot_type(HotId::Int).expect("int 已登记");
    let (class, rest) = match args.first().copied() {
        Some(first) if instance.is_type_object(first) => (first.cast::<crate::TypeObject>(), &args[1..]),
        _ => (int_type, args),
    };
    // SAFETY: class 由注册表或调用方保证存活。
    unsafe { int_new(class, rest, instance) }
}

/// `int.bit_length()` ✓（顺手 ✓）。
pub(crate) fn int_bit_length_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    // **任意精度整数**（round 67）：先前用 `bound_int`（只认 `i64`）✗ ⇒ `(10**300).bit_length()`
    // 报 `descriptor needs an int` ✗（`random.randrange` 的大区间正是这条 ✓）。
    let Some(owner) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'bit_length' of 'int' object needs an argument",
        ));
    };
    let Some(value) = instance.int_of(owner) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'bit_length' for 'int' objects doesn't apply to a foreign object",
        ));
    };
    let bits = value.to_bigint().bit_length();
    Ok(instance.new_int(bits as i64))
}


/// `int.__sizeof__`：按本实现自报的 32 位 digit 计（36 + 4×ndigits，小整数保持 40 字节）。
pub(crate) fn int_sizeof_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = bound.or_else(|| args.first().copied()) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__sizeof__' of 'int' object needs an argument",
        ));
    };
    let Some(value) = instance.int_of(owner) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__sizeof__' for 'int' objects doesn't apply to a foreign object",
        ));
    };
    let bits = value.to_bigint().bit_length() as i64;
    let digits = ((bits + 31) / 32).max(1);
    Ok(instance.new_int(36 + 4 * digits))
}

/// `int.is_integer()`：恒为 `True`。
pub(crate) fn int_is_integer_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = bound.or_else(|| args.first().copied()) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'is_integer' of 'int' object needs an argument",
        ));
    };
    if instance.int_of(owner).is_none() {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'is_integer' for 'int' objects doesn't apply to a foreign object",
        ));
    }
    Ok(instance.new_bool(true))
}

/// `int.as_integer_ratio()`：`(self, 1)`，两个元素都是基类 int。
pub(crate) fn int_as_integer_ratio_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(owner) = bound.or_else(|| args.first().copied()) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'as_integer_ratio' of 'int' object needs an argument",
        ));
    };
    let Some(value) = instance.int_of(owner) else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor 'as_integer_ratio' for 'int' objects doesn't apply to a foreign object",
        ));
    };
    let numerator = instance.new_int_value(value);
    let denominator = instance.new_int(1);
    Ok(instance.new_tuple(vec![numerator, denominator]))
}

/// base 参数：整数本体，或实现 `__index__` 的对象（返回必须是 int）。
fn base_index_value(
    instance: &Instance,
    object: NonNull<Header>,
) -> Result<Option<IntValue>, crate::ExecError> {
    if let Some(value) = instance.int_of(object) {
        return Ok(Some(value));
    }
    let Some(method) =
        crate::executor::attribute::attribute_optional(instance, object, "__index__")?
    else {
        return Ok(None);
    };
    let outcome = crate::executor::call::call_value(instance, method, &[], &[]);
    // SAFETY: method 是本函数持有的新引用。
    unsafe { instance.release_object(method.as_ptr()) };
    let result = outcome?;
    let value = instance.int_of(result);
    let type_name = if value.is_none() {
        Some(instance.type_name(instance.type_of(result)))
    } else {
        None
    };
    // SAFETY: result 是本函数持有的新引用。
    unsafe { instance.release_object(result.as_ptr()) };
    if let Some(value) = value {
        return Ok(Some(value));
    }
    Err(instance.raise_builtin_error(
        "TypeError",
        &format!(
            "__index__ returned non-int (type {})",
            type_name.unwrap_or_default()
        ),
    ))
}

/// 造一个整数实例，**类型用调用方给的类** ✓（第 610 轮 ✓）：`class N(int)` 的 `N(3)` 必须造出
/// **`N` 的实例** ✓ —— 先前一律造 `int` ✗ ⇒ `type(N(3)) is N` 为假 ✓、属性写到"没有字典的 `int`"上 ✗
///（实测报 `'int' object has no attribute 'tag' and no __dict__ …` ✓，`re/_constants.py:70` 同型 ✓）。
fn make_int(
    class: NonNull<crate::TypeObject>,
    instance: &Instance,
    value: IntValue,
) -> NonNull<Header> {
    if class == instance.singletons().int_type() {
        // 常规路径**原样** ✓（不动既有行为 ✓）
        return instance.new_int_value(value);
    }
    // 子类：布局与 `int` 相同 ✓ ⇒ 直接按**子类**类型分配 ✓（`int_of` 已放宽到认子类 ✓）
    let object = instance.alloc(crate::builtin_objects::IntObject::new(class, value));
    object.into_raw().cast::<Header>()
}

/// `int()`：0（零参形态）、整数、十进制串、**浮点**（向零截断）。
pub unsafe fn int_new(
    class: NonNull<crate::TypeObject>,
    args: &[NonNull<Header>],
    instance: &Instance,
) -> Result<NonNull<Header>, crate::ExecError> {
    // **`int.__new__(bool, 0)` ⇒ TypeError** ✓（round 47；参照原文
    // `int.__new__(bool) is not safe, use bool.__new__()` ✓，`test_bool.test_subclass` 钉住）。
    // `bool` 有自己的构造槽（真值语义）⇒ 拿 `int.__new__` 去建 `bool` 是"不安全"的。
    if Some(class) == instance.hot_type(HotId::Bool) {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "int.__new__(bool) is not safe, use bool.__new__()",
        ));
    }
    // **实测口径**（`tools/gen_constructors_fixture.py` 的 12 条里那两条 `int`）：
    //   `int('a')` ⇒ `ValueError: invalid literal for int() with base 10: 'a'`
    //   `int([])`  ⇒ `TypeError: int() argument must be a string, a bytes-like object or a real number, not 'list'`
    // 另实测：`' 12 '`／`'+12'`／`'-12'`／`'1_2'` 都接受；`'0x10'`（base 10）与 `'12.5'` 报 `ValueError`。
    // **未接线**：`base` 参数形态、非 ASCII 数字（`int('１２')` 参照**接受** ⇒ 我们不假装报 `ValueError`
    // ✗，而是如实报未实现）。
    // 任意精度本身**已落地**（`P1-11` 第一刀之后：不再有"超出 i64"这一说）。
    match args {
        [] => Ok(make_int(class, instance, IntValue::Small(0))),
        [only] => {
            if let Some(value) = instance.int_of(*only) {
                // `int(5)` ⇒ 5；`int(True)` ⇒ 1（`bool` 的载荷就是整数）；大整数原样再交回
                return Ok(make_int(class, instance, value));
            }
            if let Some(number) = instance.float_value(*only) {
                // `int(浮点)`：**向零截断**；`inf`／`nan` 各按参照实测的消息报错
                if number.is_nan() {
                    return Err(instance.raise_builtin_error(
                        "ValueError",
                        "cannot convert float NaN to integer",
                    ));
                }
                if number.is_infinite() {
                    return Err(instance.raise_builtin_error(
                        "OverflowError",
                        "cannot convert float infinity to integer",
                    ));
                }
                return Ok(make_int(
                    class,
                    instance,
                    IntValue::from_big(crate::bigint::BigInt::from_f64_truncated(number)),
                ));
            }
            // **`__int__`／`__index__`** ✓（第 722 轮 ✓）：`int(IPv4Address)` 这类外部对象走它 ✓
            // —— 放在**内建数之后、字符串之前** ✓（`int('5')` 那条路不受影响 ✓）。
            if let Some(value) = dunder_int_value(instance, *only)? {
                return Ok(make_int(class, instance, value));
            }
            // **`bytes`／`bytearray` 的十进制形态**（round 104）：参照里 `int(b'123')` 合法 ✓
            //（官方 `test_xml_dom_minicompat` 的 pickle 读 `int(b'4')` ✓）；先前只认 `str` ✗ ⇒
            // `TypeError: int() argument must be a string, a bytes-like object or a real number,
            // not 'bytes'` ✗（消息自相矛盾 ✓）。
            let text_storage: String = if let Some(text) = instance.text_value(*only) {
                text.to_owned()
            } else if let Some(raw) = instance.bytes_like_value(*only) {
                match String::from_utf8(raw) {
                    Ok(text) => text,
                    Err(_) => {
                        return Err(instance.raise_builtin_error(
                            "ValueError",
                            "invalid literal for int() with base 10",
                        ));
                    }
                }
            } else {
                let name = instance.type_name(instance.type_of(*only));
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!(
                        "int() argument must be a string, a bytes-like object or a real number, not '{name}'"
                    ),
                ));
            };
            let text: &str = &text_storage;
            // **`TS-45` ①**：`str` → `int` 的位数上限（参照实测：**前导零也计入**，
            // 符号与下划线不计；`0` ＝ 不限）。消息带实际位数，照实测原文拼。
            let limit = instance.int_max_str_digits();
            if limit != 0 {
                let digits = text.chars().filter(|character| character.is_ascii_digit()).count();
                if digits > limit as usize {
                    return Err(instance.raise_builtin_error(
                        "ValueError",
                        &format!(
                            "Exceeds the limit ({limit} digits) for integer string conversion: \
                             value has {digits} digits; use sys.set_int_max_str_digits() to increase the limit"
                        ),
                    ));
                }
            }
            match parse_decimal(text) {
                Decimal::Value(value) => {
                    Ok(make_int(class, instance, IntValue::from_big(value)))
                }
                Decimal::NotALiteral => Err(instance.raise_builtin_error(
                    "ValueError",
                    &format!("invalid literal for int() with base 10: '{text}'"),
                )),
                Decimal::NotWired => Err(crate::ExecError::Unsupported {
                    opcode: 0,
                    what: "int_new：非 ASCII 数字／超出 i64 的写法还没接线（TS-45 的任意精度是 P1-11）",
                }),
            }
        }
        // **`int(x, base)`**（第 601 轮接线 ✓；`re/_compiler.py:402` 的 `int(二进制串, 2)` 要它 ✓）。
        // 口径照参照实测 ✓：`base` 只接整数 ✓（否则 `TypeError: '<名>' object cannot be interpreted as
        // an integer` ✓）；`base` 只能是 `0` 或 `2..=36` ✓；`base == 0` 走**前缀判定** ✓
        //（`0x`／`0o`／`0b` ✓；`"0"` ✓；前导零的十进制如 `"010"` 参照**报错** ✓）；
        // `base` 为 2／8／16 时**允许**对应前缀 ✓（`int("0x10", 16)` ⇒ 16 ✓）；下划线只允许"数字之间" ✓。
        [text_arg, base_arg] => {
            let Some(value) = base_index_value(instance, *base_arg)? else {
                let name = instance.type_name(instance.type_of(*base_arg));
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    &format!("'{name}' object cannot be interpreted as an integer"),
                ));
            };
            let Some(base) = value.to_i64() else {
                return Err(instance.raise_builtin_error(
                    "ValueError",
                    "int() base must be >= 2 and <= 36, or 0",
                ));
            };
            if base != 0 && !(2..=36).contains(&base) {
                return Err(instance.raise_builtin_error(
                    "ValueError",
                    "int() base must be >= 2 and <= 36, or 0",
                ));
            }
            // **`bytes`／`bytearray` 也收** ✓（第 690 轮 ✗ 修）：参照里 `int(b'10', 2)` 合法 ✓
            //（`textwrap`／`re` 一族都靠它 ✓）⇒ 先前只认 `str` ✗ ⇒ 报
            // `TypeError: int() can't convert non-string with explicit base` ✗。字节串按 **ASCII** 解 ✓。
            let text = if let Some(text) = instance.text_value(*text_arg) {
                text
            } else if let Some(bytes) = instance.bytes_value(*text_arg) {
                match String::from_utf8(bytes.to_vec()) {
                    Ok(text) => text,
                    Err(_) => {
                        return Err(instance.raise_builtin_error(
                            "ValueError",
                            &format!("invalid literal for int() with base {base}"),
                        ));
                    }
                }
            } else {
                return Err(instance.raise_builtin_error(
                    "TypeError",
                    "int() can't convert non-string with explicit base",
                ));
            };
            match parse_radix(&text, base) {
                Some((value, radix, digits)) => {
                    let limit = instance.int_max_str_digits();
                    if limit != 0 && !radix.is_power_of_two() && digits > limit as usize {
                        return Err(instance.raise_builtin_error(
                            "ValueError",
                            &format!(
                                "Exceeds the limit ({limit} digits) for integer string conversion: \
                                 value has {digits} digits; use sys.set_int_max_str_digits() to increase the limit"
                            ),
                        ));
                    }
                    Ok(make_int(class, instance, IntValue::from_big(value)))
                }
                None => Err(instance.raise_builtin_error(
                    "ValueError",
                    &format!("invalid literal for int() with base {base}: '{text}'"),
                )),
            }
        }
        _ => Err(crate::ExecError::Unsupported {
            opcode: 0,
            what: "int_new：实参多于两个的形态还没接线",
        }),
    }
}


/// `int(text, base)` 的解析 ✓（第 601 轮）：空白／正负号／前缀／下划线都按参照实测处理 ✓。
fn parse_radix(text: &str, base: i64) -> Option<(crate::bigint::BigInt, u32, usize)> {
    let trimmed = text.trim_matches(|character: char| character.is_ascii_whitespace());
    let (negative, rest) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    let lowered = rest.to_ascii_lowercase();
    let (digits, radix, prefixed) = if base == 0 {
        if let Some(rest) = lowered.strip_prefix("0x") {
            (rest.to_owned(), 16u32, true)
        } else if let Some(rest) = lowered.strip_prefix("0o") {
            (rest.to_owned(), 8, true)
        } else if let Some(rest) = lowered.strip_prefix("0b") {
            (rest.to_owned(), 2, true)
        } else {
            (lowered, 10, false)
        }
    } else {
        let prefix = match base {
            2 => Some("0b"),
            8 => Some("0o"),
            16 => Some("0x"),
            _ => None,
        };
        match prefix.and_then(|prefix| lowered.strip_prefix(prefix)) {
            Some(stripped) => (stripped.to_owned(), base as u32, true),
            None => (lowered, base as u32, false),
        }
    };
    if digits.is_empty()
        || digits.ends_with('_')
        || digits.contains("__")
        || (digits.starts_with('_') && !prefixed)
    {
        return None;
    }
    let digits: String = digits.chars().filter(|character| *character != '_').collect();
    if digits.is_empty() {
        return None;
    }
    // base 0 的无前缀十进制只允许"全零"或非零开头（`000` 收，`010` 拒）。
    if base == 0 && !prefixed && digits.starts_with('0') && digits.chars().any(|c| c != '0') {
        return None;
    }
    let digit_count = digits.chars().count();
    let value = crate::bigint::BigInt::from_str_radix(&digits, radix)?;
    Some((if negative { value.neg() } else { value }, radix, digit_count))
}

/// `int` 的 `repr`：十进制（大整数走 `BigInt::to_decimal`）。
///
/// **`TS-45` ①的输出方向**：位数超过 `sys.get_int_max_str_digits()`（`0` ＝ 不限）⇒
/// `ValueError`（消息照参照**实测**，与输入方向那句不同：这句不带 `value has N digits`）。
pub unsafe fn int_repr(ptr: *mut Header, instance: &Instance) -> Result<String, ExecError> {
    // SAFETY: 调用方保证 ptr 指向本类型的存活对象。
    let object = unsafe { &*ptr.cast::<IntObject>() };
    let text = object.value.to_decimal();
    let limit = instance.int_max_str_digits();
    if limit != 0 && text.trim_start_matches('-').len() > limit as usize {
        return Err(instance.raise_builtin_error(
            "ValueError",
            &digit_limit_message(limit),
        ));
    }
    Ok(text)
}
