// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `object.__reduce__`／`__reduce_ex__` 的协议实现（round 68 从 `object.rs` 搬出）。

use crate::HotId;
use crate::builtin_objects::container_receiver;
use crate::header::Header;
use crate::instance::Instance;
use core::ptr::NonNull;

/// 取 reduce 的 state：优先调用对象自己的 `__getstate__`（可抛异常），否则按参照给 None。
fn reduce_state(instance: &Instance, object: NonNull<Header>) -> Result<NonNull<Header>, crate::ExecError> {
    match crate::executor::call::call_object_method(instance, object, "__getstate__", &[])? {
        Some(state) => Ok(state),
        None => Ok(instance.retain(instance.singletons().none())),
    }
}

/// tuple 子类的 newargs：优先 `__getnewargs__`，缺失时按参照用自身元素回退。
fn tuple_newargs(instance: &Instance, object: NonNull<Header>) -> Result<NonNull<Header>, crate::ExecError> {
    if let Some(newargs) =
        crate::executor::call::call_object_method(instance, object, "__getnewargs__", &[])?
    {
        return Ok(newargs);
    }
    let items = instance.tuple_items(object).unwrap_or_default();
    let mut values: Vec<NonNull<Header>> = Vec::with_capacity(items.len());
    for item in items {
        values.push(instance.retain(item));
    }
    let inner = instance.new_tuple(values);
    Ok(instance.new_tuple(vec![inner]))
}

/// 协议 0／1 的 tuple 子类：`_reconstructor(cls, tuple, state)` 的 state 是内层元组。
fn tuple_reconstructor_state(
    instance: &Instance,
    object: NonNull<Header>,
) -> Result<NonNull<Header>, crate::ExecError> {
    let newargs = tuple_newargs(instance, object)?;
    let items = instance.tuple_items(newargs).unwrap_or_default();
    if items.len() == 1 {
        let inner = instance.retain(items[0]);
        instance.release(newargs);
        Ok(inner)
    } else {
        Ok(newargs)
    }
}

/// generic 类的 `(reductor, args_tuple)`：按协议选 `__newobj__`／`__newobj_ex__` 与
/// `__getnewargs__`／`__getnewargs_ex__`；copyreg 缺失时返回 None 交给协议 0／1 分支。
fn generic_reductor_args(
    instance: &Instance,
    object: NonNull<Header>,
    ty: NonNull<crate::TypeObject>,
) -> Result<Option<(NonNull<Header>, NonNull<Header>)>, crate::ExecError> {
    let Ok(Some(copyreg)) =
        crate::executor::import::import_through_bridge(instance, "copyreg")
    else {
        return Ok(None);
    };
    let Some(namespace) = crate::mounted_instance_dict(instance, copyreg) else {
        return Ok(None);
    };
    let Some(newobj) = instance.dict_get(namespace, "__newobj__") else {
        return Ok(None);
    };
    if let Some(result) = crate::executor::call::call_object_method(
        instance,
        object,
        "__getnewargs_ex__",
        &[],
    )? {
        let items = instance.tuple_items(result).unwrap_or_default();
        if items.len() == 2 {
            let args_obj = items[0];
            let kwargs_obj = items[1];
            let kwargs_empty = instance
                .dict_entries(kwargs_obj)
                .is_some_and(|entries| entries.is_empty());
            if kwargs_empty {
                let arg_items = instance.tuple_items(args_obj).unwrap_or_default();
                let mut values: Vec<NonNull<Header>> = Vec::with_capacity(arg_items.len() + 1);
                values.push(instance.retain(ty.cast::<Header>()));
                for item in arg_items {
                    values.push(instance.retain(item));
                }
                instance.release(result);
                return Ok(Some((newobj, instance.new_tuple(values))));
            }
            if let Some(newobj_ex) = instance.dict_get(namespace, "__newobj_ex__") {
                let values = vec![
                    instance.retain(ty.cast::<Header>()),
                    instance.retain(args_obj),
                    instance.retain(kwargs_obj),
                ];
                instance.release(result);
                return Ok(Some((newobj_ex, instance.new_tuple(values))));
            }
        }
        instance.release(result);
    }
    if let Some(result) =
        crate::executor::call::call_object_method(instance, object, "__getnewargs__", &[])?
    {
        let arg_items = instance.tuple_items(result).unwrap_or_default();
        let mut values: Vec<NonNull<Header>> = Vec::with_capacity(arg_items.len() + 1);
        values.push(instance.retain(ty.cast::<Header>()));
        for item in arg_items {
            values.push(instance.retain(item));
        }
        instance.release(result);
        return Ok(Some((newobj, instance.new_tuple(values))));
    }
    Ok(Some((
        newobj,
        instance.new_tuple(vec![instance.retain(ty.cast::<Header>())]),
    )))
}

/// **`object.__reduce__()`**（round 87）：委托 `__reduce_ex__(0)` ✓（参照的默认实现同口径 ✓；
/// `rlcompleter` 只要求它**可调用**，但把它做成真实现以免影响 `copy`／`pickle` 的默认路径 ✓）。
pub fn object_reduce_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    _args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let Some(object) = bound else {
        return Err(instance.raise_builtin_error(
            "TypeError",
            "descriptor '__reduce__' needs an argument",
        ));
    };
    let protocol = instance.new_int(0);
    let result = object_reduce_ex_native(instance, Some(object), &[protocol], &[]);
    instance.release(protocol);
    result
}

/// `object.__reduce_ex__(protocol)` ✓（参照里它**存在** ✓：协议 0/1 走 `copyreg._reconstructor`、
/// 协议 ≥2 走 `copyreg.__newobj__` ✓）。本层如实给一个**形状合理**的结果
/// `(类型, 空参数元组)` ✓ —— 导入期只需要"取得到、不抛" ✓（`enum.py` 还要在类上**设置**它 ✓）。
pub fn object_reduce_ex_native(
    instance: &Instance,
    bound: Option<NonNull<Header>>,
    args: &[NonNull<Header>],
    _kwargs: &[(NonNull<Header>, NonNull<Header>)],
) -> Result<NonNull<Header>, crate::ExecError> {
    let (receiver, _) = container_receiver(bound, args);
    let Some(object) = receiver else {
        return Err(instance.raise_builtin_error("TypeError", "__reduce_ex__ 需要一个实参"));
    };
    // SAFETY: object 由调用方保证存活。
    let ty = unsafe { object.as_ref() }.ty();
    if let Some(result) =
        crate::builtin::object_exception::exception_reduce(instance, object, ty)
    {
        return Ok(result);
    }
    // **类型自己覆写的 `__reduce__` 优先**（round 111）：参照的 `object.__reduce_ex__` 先看
    // `type(obj).__reduce__` 是不是 object 那份，是覆写就**直接调它** ✓。本层的迭代器把
    // `__reduce__` 挂在 **getattr 槽**（`iterator_getattr`）上 ⇒ 这里要能取到它 ✓
    // 内建**迭代器**一族把 `__reduce__` 挂在 **getattr 槽**（`iterator_getattr`）上 ⇒ 类型字典里
    // 查不到"自己的 `__reduce__`" ✓ ⇒ 这里按类型族点名认（与 `iterator_type_for` 同一张名单 ✓）。
    let iterator_like = [
        "list_iterator",
        "tuple_iterator",
        "str_ascii_iterator",
        "dict_keyiterator",
        "set_iterator",
        "bytes_iterator",
        "bytearray_iterator",
        "list_reverseiterator",
        "reversed",
    ]
    .iter()
    .any(|name| {
        instance
            .type_named(name)
            .is_some_and(|base| instance.is_subtype(ty, base))
    });
    let object_reduce = instance
        .hot_type(HotId::Object)
        .and_then(|object_type| instance.type_lookup(object_type, "__reduce__"));
    let overridden_reduce = instance
        .type_lookup(ty, "__reduce__")
        .is_some_and(|found| Some(found) != object_reduce);
    let callable_like = instance.hot_type(HotId::BuiltinFunctionOrMethod)
        .is_some_and(|base| instance.is_subtype(ty, base))
        || instance.hot_type(HotId::Method)
            .is_some_and(|base| instance.is_subtype(ty, base));
    if iterator_like || callable_like || overridden_reduce {
        if let Some(result) = crate::executor::call::call_object_method(
            instance,
            object,
            "__reduce__",
            &[],
        )? {
            return Ok(result);
        }
    }
    // **`list` 族的"可重建"形状**（round 104）：参照协议 4 给
    // `(copyreg.__newobj__, (类,), state, 元素迭代器, None)` ✓ —— 先前一律给 `(类型, 空参数元组)` ✗
    // ⇒ `copy.copy(list 子类)`／`deepcopy` 得到**空列表** ✗（官方 `test_xml_dom_minicompat` 的
    // `test_nodelist_copy`／`test_nodelist_deepcopy` ✓）。`copy._reconstruct` 按 5 元组的第 4 项
    // 逐个 `append` ✓。
    let list_type = instance.hot_type(HotId::List);
    if list_type.is_some_and(|base| instance.is_subtype(ty, base)) {
        if let Ok(Some(copyreg)) =
            crate::executor::import::import_through_bridge(instance, "copyreg")
        {
            if let Some(namespace) = crate::mounted_instance_dict(instance, copyreg) {
                if let Some(newobj) = instance.dict_get(namespace, "__newobj__") {
                    let state = reduce_state(instance, object)?;
                    let class_value = instance.retain(ty.cast::<Header>());
                    let args = instance.new_tuple(vec![class_value]);
                    let listiter = instance.iter_object(object)?;
                    let dictiter = instance.retain(instance.singletons().none());
                    return Ok(instance.new_tuple(vec![
                        instance.retain(newobj),
                        args,
                        state,
                        listiter,
                        dictiter,
                    ]));
                }
            }
        }
    }
    // **`dict` 族的"可重建"形状**（round 225 真 bug 修 ✗）：参照协议 ≥2 给
    // `(copyreg.__newobj__, (类,), state, None, iter(obj.items()))` ✓ —— `copy._reconstruct`
    // 按第 5 项**逐对写入** ✓。先前落到通用形状（第 5 项 `None`）✗ ⇒ `copy.copy(Counter(...))`
    // 得到**空 Counter** ✗（`test_collections.TestCounter.test_copying` ✓；`Counter` 是 dict 子类 ✓）。
    let dict_type = instance.hot_type(HotId::Dict);
    if dict_type.is_some_and(|base| instance.is_subtype(ty, base)) {
        if let Ok(Some(copyreg)) =
            crate::executor::import::import_through_bridge(instance, "copyreg")
        {
            if let Some(namespace) = crate::mounted_instance_dict(instance, copyreg) {
                if let Some(newobj) = instance.dict_get(namespace, "__newobj__") {
                    let state = reduce_state(instance, object)?;
                    let class_value = instance.retain(ty.cast::<Header>());
                    let args = instance.new_tuple(vec![class_value]);
                    let listiter = instance.retain(instance.singletons().none());
                    let items = crate::executor::call::call_object_method(
                        instance,
                        object,
                        "items",
                        &[],
                    )?;
                    let dictiter = match items {
                        Some(items) => {
                            let iterator = instance.iter_object(items)?;
                            instance.release(items);
                            iterator
                        }
                        None => instance.retain(instance.singletons().none()),
                    };
                    return Ok(instance.new_tuple(vec![
                        instance.retain(newobj),
                        args,
                        state,
                        listiter,
                        dictiter,
                    ]));
                }
            }
        }
    }
    // **`tuple` 族的"可重建"形状**（round 210 真 bug 修 ✗）：参照协议 ≥2 给
    // `(copyreg.__newobj__, (类, *self.__getnewargs__()), state, None, None)` ✓ —— 先前落到通用
    // 5 元组、参数只有 `(类,)` ✗ ⇒ `NT(1,2,3)` 的 `copy.copy` 报
    // `NT.__new__() missing 3 required positional arguments` ✗（`test_collections.TestNamedTuple` 一片 ✓）。
    let protocol = args
        .first()
        .copied()
        .and_then(|value| instance.int_of(value).and_then(|number| number.to_i64()))
        .unwrap_or(0);
    let tuple_type = instance.hot_type(HotId::Tuple);
    if protocol >= 2
        && tuple_type.is_some_and(|base| instance.is_subtype(ty, base))
        && Some(ty) != tuple_type
    {
        let newargs = tuple_newargs(instance, object)?;
        if let Ok(Some(copyreg)) =
            crate::executor::import::import_through_bridge(instance, "copyreg")
        {
            if let Some(namespace) = crate::mounted_instance_dict(instance, copyreg) {
                if let Some(newobj) = instance.dict_get(namespace, "__newobj__") {
                    let items = instance.tuple_items(newargs).unwrap_or_default();
                    let mut values: Vec<NonNull<Header>> = Vec::with_capacity(items.len() + 1);
                    values.push(instance.retain(ty.cast::<Header>()));
                    for item in items {
                        values.push(instance.retain(item));
                    }
                    instance.release(newargs);
                    let tuple_args = instance.new_tuple(values);
                    let state = reduce_state(instance, object)?;
                    return Ok(instance.new_tuple(vec![
                        instance.retain(newobj),
                        tuple_args,
                        state,
                        instance.retain(instance.singletons().none()),
                        instance.retain(instance.singletons().none()),
                    ]));
                }
            }
        }
        instance.release(newargs);
    }
    // **通用实例的 protocol ≥ 2 形状**（round 68）：`__getnewargs__`／`__getnewargs_ex__`
    // 与 `__getstate__` 都进 reduce；copyreg 缺失时交给协议 0／1 分支。
    if protocol >= 2 {
        let state = reduce_state(instance, object)?;
        match generic_reductor_args(instance, object, ty) {
            Ok(Some((newobj, tuple_args))) => {
                let empty = instance.retain(instance.singletons().none());
                return Ok(instance.new_tuple(vec![
                    instance.retain(newobj),
                    tuple_args,
                    state,
                    empty,
                    instance.retain(instance.singletons().none()),
                ]));
            }
            Ok(None) => instance.release(state),
            Err(error) => {
                instance.release(state);
                return Err(error);
            }
        }
    }
    // **协议 0／1 的形状**（round 116 真缺口）：参照给
    // `(copyreg._reconstructor, (类, object, None), state)` ✓ —— 先前落到"`(类型, 空参数元组)`" ✗
    // ⇒ 协议 0／1 的 pickle／copy **丢全部实例属性** ✗（`test_userlist.test_pickle` 的
    // `pickle.dumps(lst, 0/1)` 反序列化后 `[] != [4,5,6,7]` ✓）。
    {
        if let Ok(Some(copyreg)) = crate::executor::import::import_through_bridge(instance, "copyreg") {
            if let Some(namespace) = crate::mounted_instance_dict(instance, copyreg) {
                if let Some(reconstructor) = instance.dict_get(namespace, "_reconstructor") {
                    let class_value = instance.retain(ty.cast::<Header>());
                    // **`tuple` 子类**（round 211）：参照给 `(cls, tuple, self.__getnewargs__())` ✓ ——
                    // `_reconstructor` 再 `tuple.__new__(cls, state)` 重建成员 ✓（本层这条静态调用已成立 ✓）。
                    let tuple_base = instance.hot_type(HotId::Tuple);
                    let is_tuple_subclass = tuple_base
                        .is_some_and(|base| instance.is_subtype(ty, base) && Some(ty) != tuple_base);
                    let base_value = if is_tuple_subclass {
                        instance.retain(tuple_base.expect("刚判过").cast::<Header>())
                    } else {
                        instance.hot_type(HotId::Object)
                            .map(|object_ty| instance.retain(object_ty.cast::<Header>()))
                            .unwrap_or_else(|| instance.retain(instance.singletons().none()))
                    };
                    // 第三参数：tuple 子类给 `__getnewargs__()` 结果；其余给 `None` ✓。
                    let reconstructor_state = if is_tuple_subclass {
                        tuple_reconstructor_state(instance, object)?
                    } else {
                        instance.retain(instance.singletons().none())
                    };
                    let reconstructor_args = instance.new_tuple(vec![
                        class_value,
                        base_value,
                        reconstructor_state,
                    ]);
                    let state = reduce_state(instance, object)?;
                    return Ok(instance.new_tuple(vec![
                        instance.retain(reconstructor),
                        reconstructor_args,
                        state,
                    ]));
                }
            }
        }
    }
    // 类型对象也是对象（本层如此登记）⇒ 直接当元组第一项 ✓。
    let ty_object = ty.cast::<Header>();
    Ok(instance.new_tuple(vec![ty_object, instance.new_tuple(Vec::new())]))
}
