// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! `yield from` 的委托链、throw/close 路由与目标读取（round 42 从 `generators.rs` 拆出）。
use super::*;

/// **A-2b**：`yield from` 委托链（**外→内**），链上**每层持一份引用**（`Drop` 全部归还）。
///
/// 先前只存裸指针、靠"每层被上一层帧值栈保活"—— 当前回卷顺序（只向 index-1 走、
/// 经过的层不再解引用）是安全的，但那是**隐式不变量**；这里改成显式持引用，
/// 以后若回卷顺序改动（例如回头读深层生成器）也不会 UAF。900 层也就 900 次 incref。
pub(crate) struct YieldFromChain<'a> {
    pub(crate) instance: &'a Instance,
    pub(crate) items: Vec<NonNull<Header>>,
}

impl<'a> YieldFromChain<'a> {
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    #[inline]
    pub(crate) fn get(&self, index: usize) -> NonNull<Header> {
        self.items[index]
    }

    pub(crate) fn last(&self) -> Option<NonNull<Header>> {
        self.items.last().copied()
    }
}

impl Drop for YieldFromChain<'_> {
    fn drop(&mut self) {
        for item in &self.items {
            // SAFETY: 每个条目都是本链新增的一份引用，这里归还。
            unsafe { self.instance.release_object(item.as_ptr()) };
        }
    }
}

/// **立即的被委托对象**（round 42）：生成器挂起于 `yield from` 时，值栈顶那个对象——
/// **不要求是生成器**（`yield from range(10)` 的 `range_iterator`、自定义迭代器都算）。
/// 返回**新引用**；没挂起或不在 `yield from` 给 `None`。
pub(crate) fn yield_from_target(
    instance: &Instance,
    generator: NonNull<Header>,
) -> Result<Option<NonNull<Header>>, ExecError> {
    // SAFETY: 调用方保证 generator 存活。
    let object = unsafe { &*generator.as_ptr().cast::<GeneratorObject>() };
    // SAFETY: 帧由生成器持有，存活。
    let frame = unsafe { &*object.frame().as_ptr().cast::<Frame>() };
    if !frame.is_suspended() || !frame.suspended_yield_from() {
        return Ok(None);
    }
    let Some(target) = frame.suspended_stack_top(instance) else {
        return Ok(None);
    };
    // SAFETY: target 由挂起帧的值栈持有，这里新增一份引用交给调用方。
    unsafe { instance.incref_object(target.as_ptr()) };
    Ok(Some(target))
}

/// **A-2b**：沿 `yield from` 委托链收集生成器（**外→内**；显式循环）。
///
/// `_PyGen_yf` 等价：生成器挂起于 `yield from` 时，被委托对象就是挂起点值栈 TOS
/// （`YIELD_VALUE` 已把让出值弹掉、`SEND` 把接收者留在下面）。只沿**生成器**走；
/// 普通子迭代器（`yield from [1, 2]`）到此为止 —— 其 throw/close 语义保持基线
/// （参照里对没有 `throw`／`close` 的子迭代器也是"把异常抛回本层"）。
///
/// 链长受 `recursion_limit` 约束（超限报可捕获 `RecursionError`）；本函数**不递归**。
pub(crate) fn yield_from_chain<'a>(
    instance: &'a Instance,
    generator: NonNull<Header>,
) -> Result<YieldFromChain<'a>, ExecError> {
    let limit = instance.recursion_limit();
    let generator_type = instance.hot_type(HotId::Generator);
    let mut items: Vec<NonNull<Header>> = Vec::new();
    let mut current = generator;
    loop {
        // SAFETY: current 存活（外层由调用方／上一层帧值栈保活），本链新增一份引用。
        unsafe { instance.incref_object(current.as_ptr()) };
        items.push(current);
        if items.len() > limit {
            // 未构造完成也要归还本链已加的引用。
            for item in &items {
                // SAFETY: 上面逐条新增。
                unsafe { instance.release_object(item.as_ptr()) };
            }
            return Err(instance
                .raise_builtin_error("RecursionError", "maximum recursion depth exceeded"));
        }
        // SAFETY: current 是生成器（调用方／下面的 subtype 检查保证），存活。
        let object = unsafe { &*current.as_ptr().cast::<GeneratorObject>() };
        // SAFETY: 帧由生成器持有，存活。
        let frame = unsafe { &*object.frame().as_ptr().cast::<Frame>() };
        // **只在挂起态**沿链走：执行中的帧 `suspended_yield_from` 可能是上次挂起的残值
        //（`Frame::resume` 现在会清它，这里再挡一道）；挂起时值栈在恢复点里，读恢复点栈顶。
        if !frame.is_suspended() || !frame.suspended_yield_from() {
            break;
        }
        let Some(receiver) = frame.suspended_stack_top(instance) else {
            break;
        };
        // SAFETY: receiver 在帧值栈上，存活。
        let receiver_type = unsafe { receiver.as_ref() }.ty();
        let Some(generator_type) = generator_type else {
            break;
        };
        if !instance.is_subtype(receiver_type, generator_type) {
            break;
        }
        // 已结束／正在执行的被委托生成器不再深入（交给它自己的 resume 语义）。
        // SAFETY: receiver 是生成器（subtype 检查）。
        let receiver_object = unsafe { &*receiver.as_ptr().cast::<GeneratorObject>() };
        if receiver_object.finished() || receiver_object.running() {
            break;
        }
        current = receiver;
    }
    Ok(YieldFromChain { instance, items })
}

/// **A-2b**：内层生成器已"返回"（`StopIteration.value`）⇒ 把父帧从 `yield from` 挂起点
/// 送到 `END_SEND`（值压栈、ip 指向 `SEND` 前向目标）并继续执行父帧。
///
/// `value` 是**新引用**（交给父帧值栈；失败路径归还）。
pub(crate) fn complete_yield_from<'a>(
    instance: &'a Instance,
    generator: NonNull<Header>,
    value: NonNull<Header>,
) -> Result<GeneratorOutcome, ExecError> {
    // SAFETY: generator 是链上存活的生成器。
    let object = unsafe { &*generator.as_ptr().cast::<GeneratorObject>() };
    let frame_header = object.frame();
    // SAFETY: 帧由生成器持有，存活；目标在挂起时由 `SEND` 记录。
    let target = unsafe { &*frame_header.as_ptr().cast::<Frame>() }.yield_from_return_target();
    let generator_frame = Owned::new(
        // SAFETY: 新增一份引用交给守卫。
        {
            unsafe { instance.incref_object(frame_header.as_ptr()) };
            frame_header.cast::<Frame>()
        },
        instance,
    );
    if generator_frame.get().is_suspended() {
        if let Err(error) = generator_frame.get().resume() {
            // SAFETY: 还没交给帧，value 仍归本函数。
            unsafe { instance.release_object(value.as_ptr()) };
            return Err(error.into());
        }
    }
    // **A-2b**：这里也在执行生成器体（把父帧送到 `END_SEND`）⇒ 与 `resume_generator` 一样
    // 记账 `running`（若父帧的代码里再操作自身，能按参照报 `ValueError: … already executing`）。
    object.set_running(true);
    generator_frame.get().set_instruction_pointer(target);
    // 值栈此时是 `[接收者]`；压上返回值后从 `END_SEND` 继续（它会把接收者收掉）。
    if let Err(error) = generator_frame.get().push(value) {
        // SAFETY: push 失败没接手 value。
        unsafe { instance.release_object(value.as_ptr()) };
        // 失败路径也要清 `running`（否则生成器永久 already executing）。
        object.set_running(false);
        return Err(error.into());
    }
    let outcome = match execute(instance, &generator_frame) {
        Ok(ExecOutcome::Yielded(value)) => Ok(GeneratorOutcome::Yielded(value)),
        Ok(ExecOutcome::Returned(value)) => {
            object.mark_finished();
            Ok(GeneratorOutcome::Returned(value_into_raw(instance, value)))
        }
        Err(error) => {
            object.mark_finished();
            Err(error)
        }
    };
    object.set_running(false);
    outcome
}

/// **A-2b**：`gen.throw(exc)` 的 PEP 380 链路由 —— 异常沿委托链送到**最内层**生成器的
/// 挂起点，再按"内层让出／返回／抛异常"逐层回卷（显式循环，不吃原生栈）。
pub(crate) fn generator_throw_through_yield_from<'a>(
    instance: &'a Instance,
    chain: &YieldFromChain<'a>,
    generator: NonNull<Header>,
    exception: NonNull<Header>,
) -> Result<GeneratorOutcome, ExecError> {
    if chain.len() == 1 {
        return resume_generator_with_raise(instance, generator, exception);
    }
    // **`close_on_genexit`**：`throw(GeneratorExit)` 先把子链关掉（参照 `gen_close_iter`），
    // 再把 `GeneratorExit` 抛进本层生成器。
    // SAFETY: exception 由调用方保证存活。
    let exception_type = unsafe { exception.as_ref() }.ty();
    let generator_exit = instance
        .hot_type(HotId::GeneratorExit)
        .expect("GeneratorExit 已登记");
    if instance.is_subtype(exception_type, generator_exit) {
        // 子链（被委托那一段）单独建一份链（RAII 持有引用），按 `gen_close_iter` 关掉。
        let sub = yield_from_chain(instance, chain.get(1))?;
        match generator_close_through_yield_from(instance, &sub) {
            Ok(outcome) => {
                // 子链正常关掉 ⇒ 照 `gen_close_iter` 把 `GeneratorExit` 抛进本层。
                // `close` 的返回值（内层 return 值）对 `throw(GeneratorExit)` 无意义 ⇒ 归还。
                if let GeneratorOutcome::Returned(value) = outcome {
                    // SAFETY: value 是 close 路由交出的新引用。
                    unsafe { instance.release_object(value.as_ptr()) };
                }
                return resume_generator_with_raise(instance, generator, exception);
            }
            Err(ExecError::Raised { exception: raised }) => {
                // 子链关闭途中抛出其它异常 ⇒ 抛进本层挂起点（本层的 except 可接住）。
                let pointer = raised.get();
                let outcome = resume_generator_with_raise(instance, generator, pointer);
                raised.discard();
                return outcome;
            }
            Err(other) => return Err(other),
        }
    }
    let mut outcome =
        resume_generator_with_raise(instance, chain.last().expect("链非空"), exception);
    for index in (0..chain.len() - 1).rev() {
        let parent = chain.get(index);
        outcome = match outcome {
            Ok(GeneratorOutcome::Yielded(value)) => {
                // 内层让出的值就是本次 `throw` 的返回值（外层各层保持挂起）。
                return Ok(GeneratorOutcome::Yielded(value));
            }
            Ok(GeneratorOutcome::Returned(value)) => {
                complete_yield_from(instance, parent, value)
            }
            Err(ExecError::Raised { exception: raised }) => {
                // SAFETY: raised 持有存活异常对象。
                let raised_type = unsafe { raised.get().as_ref() }.ty();
                let stop_iteration = instance
                    .hot_type(HotId::StopIteration)
                    .expect("StopIteration 已登记");
                if instance.is_subtype(raised_type, stop_iteration) {
                    // 内层逃出的 `StopIteration` ⇒ 外层 `yield from` 以它的 `value` 完成。
                    // SAFETY: 类型已确认。
                    let value = unsafe {
                        &*raised.get().as_ptr().cast::<ExceptionObject>()
                    }
                    .args()
                    .first()
                    .copied();
                    let value = match value {
                        Some(value) => {
                            // SAFETY: 值由异常对象持有，新增一份交给父帧。
                            unsafe { instance.incref_object(value.as_ptr()) };
                            value
                        }
                        None => instance.new_none(),
                    };
                    raised.discard();
                    complete_yield_from(instance, parent, value)
                } else {
                    // 其余异常：在父帧挂起点重抛（父帧的 try/except 能接住）。
                    let pointer = raised.get();
                    let result = resume_generator_with_raise(instance, parent, pointer);
                    raised.discard();
                    result
                }
            }
            Err(other) => return Err(other),
        };
    }
    outcome
}

/// **A-2b**：`gen.close()` 的 PEP 380 链路由 —— 从**最内层**开始逐层收 `GeneratorExit`
/// （显式循环、不吃原生栈；顺序＝最内层 `finally` 先、再逐层向外）。
///
/// 返回 `GeneratorOutcome::Returned(value)` 表示 `close()` 的返回值（最外层关掉时的返回值）；
/// "关闭中又让出" 照参照报 `RuntimeError: generator ignored GeneratorExit`。
pub(crate) fn generator_close_through_yield_from<'a>(
    instance: &'a Instance,
    chain: &YieldFromChain<'a>,
) -> Result<GeneratorOutcome, ExecError> {
    if chain.len() == 1 {
        // 防御性：单层不应走这里；按"抛 GeneratorExit"一层的语义处理。
        return close_one_generator(instance, chain.get(0));
    }
    let generator_exit = instance
        .hot_type(HotId::GeneratorExit)
        .expect("GeneratorExit 已登记");
    // 一份 `GeneratorExit` 新引用，循环里每次借给 `resume_generator_with_raise`。
    let exit = crate::raise_guard::PendingRef::from_owned(
        instance,
        crate::builtin_objects::exception_instance(instance, "GeneratorExit", Vec::new()),
    );
    // 待注入外层的异常：`None` ⇒ `GeneratorExit`；`Some` ⇒ 内层关闭途中抛出的其它异常。
    let mut pending: Option<crate::raise_guard::RaiseRef> = None;
    let mut result: Option<NonNull<Header>> = None;
    for index in (0..chain.len()).rev() {
        let level = chain.get(index);
        let outermost = index == 0;
        let pointer = match &pending {
            Some(raised) => raised.get(),
            None => exit.get().expect("GeneratorExit 存活"),
        };
        let outcome = resume_generator_with_raise(instance, level, pointer);
        // 旧 pending 已借出且不再需要（下面按本轮结果重设）。
        if let Some(previous) = pending.take() {
            previous.discard();
        }
        match outcome {
            Ok(GeneratorOutcome::Yielded(value)) => {
                // 关闭中又让出 ⇒ `RuntimeError: generator ignored GeneratorExit`。
                // SAFETY: value 是新引用，用不上了。
                unsafe { instance.release_object(value.as_ptr()) };
                let error = ExecError::Raised {
                    exception: crate::raise_guard::RaiseRef::from_owned(
                        instance,
                        crate::builtin_objects::exception_instance(
                            instance,
                            "RuntimeError",
                            vec![instance.new_str("generator ignored GeneratorExit")],
                        ),
                    ),
                };
                if outermost {
                    return Err(error);
                }
                if let ExecError::Raised { exception } = error {
                    pending = Some(exception);
                }
            }
            Ok(GeneratorOutcome::Returned(value)) => {
                if outermost {
                    result = Some(value);
                } else {
                    // SAFETY: 内层的关闭返回值对整条链无意义（参照同样丢弃）。
                    unsafe { instance.release_object(value.as_ptr()) };
                }
            }
            Err(ExecError::Raised { exception: raised }) => {
                // SAFETY: raised 持有存活异常对象。
                let raised_type = unsafe { raised.get().as_ref() }.ty();
                if instance.is_subtype(raised_type, generator_exit) {
                    // 正常关闭：继续向外抛 `GeneratorExit`。
                    raised.discard();
                } else if instance.type_name(raised_type) == "StopIteration" {
                    // 参照口径：`StopIteration` ⇒ 取它的值当 close 的返回值。
                    // SAFETY: 类型身份已确认。
                    let value = unsafe {
                        &*raised.get().as_ptr().cast::<ExceptionObject>()
                    }
                    .args()
                    .first()
                    .copied();
                    let value = match value {
                        Some(value) => {
                            // SAFETY: 值由异常对象持有，新增一份。
                            unsafe { instance.incref_object(value.as_ptr()) };
                            value
                        }
                        None => instance.new_none(),
                    };
                    raised.discard();
                    if outermost {
                        result = Some(value);
                    } else {
                        // SAFETY: 内层返回值丢弃。
                        unsafe { instance.release_object(value.as_ptr()) };
                    }
                } else if outermost {
                    return Err(ExecError::Raised { exception: raised });
                } else {
                    // 关闭途中的其它异常 ⇒ 抛进外层挂起点（外层 try/except 能接住）。
                    pending = Some(raised);
                }
            }
            Err(other) => return Err(other),
        }
    }
    let value = result.unwrap_or_else(|| instance.new_none());
    Ok(GeneratorOutcome::Returned(value))
}

/// 单层 `close()` 的兜底路径（链路由的防御分支；语义同 `generator_close_native`）。
pub(crate) fn close_one_generator(
    instance: &Instance,
    generator: NonNull<Header>,
) -> Result<GeneratorOutcome, ExecError> {
    let exit = crate::raise_guard::PendingRef::from_owned(
        instance,
        crate::builtin_objects::exception_instance(instance, "GeneratorExit", Vec::new()),
    );
    match resume_generator_with_raise(instance, generator, exit.get().expect("GeneratorExit 存活")) {
        Ok(GeneratorOutcome::Yielded(value)) => {
            // SAFETY: value 是新引用。
            unsafe { instance.release_object(value.as_ptr()) };
            Err(crate::executor::runtime::raise_builtin(
                instance,
                "RuntimeError",
                "generator ignored GeneratorExit",
            ))
        }
        Ok(outcome) => Ok(outcome),
        Err(ExecError::Raised { exception }) => {
            // SAFETY: exception 是存活对象。
            let ty = unsafe { exception.get().as_ref() }.ty();
            let generator_exit = instance
                .hot_type(HotId::GeneratorExit)
                .expect("GeneratorExit 已登记");
            if instance.is_subtype(ty, generator_exit) {
                exception.discard();
                Ok(GeneratorOutcome::Returned(instance.new_none()))
            } else {
                Err(ExecError::Raised { exception })
            }
        }
        Err(other) => Err(other),
    }
}


/// 从已确认的 `StopIteration` 异常里取 `.value`（无实参给 `None`），并消费这份异常引用。
pub(crate) fn take_stop_iteration_value(
    instance: &Instance,
    exception: crate::raise_guard::RaiseRef,
) -> NonNull<Header> {
    // SAFETY: 调用方已确认 exception 是 StopIteration；载荷是 ExceptionObject。
    let value = unsafe {
        &*exception.get().as_ptr().cast::<crate::builtin_objects::ExceptionObject>()
    }
    .args()
    .first()
    .copied();
    let value = match value {
        Some(value) => {
            // SAFETY: 值由异常对象持有，这里新增一份交给调用方。
            unsafe { instance.incref_object(value.as_ptr()) };
            value
        }
        None => instance.singletons().none(),
    };
    exception.discard();
    value
}

/// **报告一次 unraisable 异常**（round 42）：构造 `sys.unraisablehook` 要的参数字典对象
/// （`types.SimpleNamespace`，字段同 CPython 的 `UnraisableHookArgs`）并调用当前 hook；
/// hook 自身抛的异常吞掉（避免递归）。用于 PEP 380 关闭被委托迭代器时的错误。
fn report_unraisable_error(instance: &Instance, error: ExecError, err_msg: &str) {
    let ExecError::Raised { exception } = error else {
        return;
    };
    let Some(modules) = instance.modules() else {
        exception.discard();
        return;
    };
    let Some(sys) = instance.dict_get(modules, "sys") else {
        exception.discard();
        return;
    };
    let hook = match crate::executor::attribute_optional_protocol(instance, sys, "unraisablehook") {
        Ok(Some(hook)) => hook,
        Ok(None) => {
            exception.discard();
            return;
        }
        Err(error) => {
            discard_error(instance, &error);
            exception.discard();
            return;
        }
    };
    // SAFETY: exception 是存活对象。
    let exc_type = instance.type_value(unsafe { exception.get().as_ref() }.ty());
    let err_text = instance.new_str(err_msg);
    let none = instance.singletons().none();
    let args = crate::make_simple_namespace(
        instance,
        &[
            ("exc_type", exc_type),
            ("exc_value", exception.get()),
            ("exc_traceback", none),
            ("err_msg", err_text),
            ("object", none),
        ],
    );
    // SAFETY: 这两个是上面新建的引用；`make_simple_namespace` 已各 retain 一份。
    unsafe {
        instance.release_object(exc_type.as_ptr());
        instance.release_object(err_text.as_ptr());
    }
    let Some(args) = args else {
        // SAFETY: hook 是本函数的新引用。
        unsafe { instance.release_object(hook.as_ptr()) };
        exception.discard();
        return;
    };
    let outcome = crate::executor::call::call_value(instance, hook, &[args], &[]);
    // SAFETY: 都是本函数的新引用。
    unsafe {
        instance.release_object(hook.as_ptr());
        instance.release_object(args.as_ptr());
    }
    match outcome {
        Ok(value) => {
            // SAFETY: 回调返回值是本函数的新引用。
            unsafe { instance.release_object(value.as_ptr()) };
        }
        Err(error) => discard_error(instance, &error),
    }
    exception.discard();
}

/// **关闭非生成器被委托对象**（`yield from` 的 `close`／`throw(GeneratorExit)` 路由）：
/// 找到 `close` 就调用（期间外层生成器标记 running），属性查找／调用的错误按参照走
/// unraisable；没有 `close` 则什么也不做。
pub(crate) fn close_delegated_target(
    instance: &Instance,
    generator: NonNull<Header>,
    target: NonNull<Header>,
) {
    let method = match crate::executor::attribute_optional_protocol(instance, target, "close") {
        Ok(Some(method)) => method,
        Ok(None) => return,
        Err(error) => {
            report_unraisable_error(instance, error, "Exception ignored while closing generator");
            return;
        }
    };
    // SAFETY: generator 由调用方保证存活。
    let object = unsafe { &*generator.as_ptr().cast::<GeneratorObject>() };
    let previous = object.running();
    object.set_running(true);
    let outcome = crate::executor::call::call_value(instance, method, &[], &[]);
    object.set_running(previous);
    // SAFETY: method 是本函数的新引用。
    unsafe { instance.release_object(method.as_ptr()) };
    match outcome {
        Ok(value) => {
            // SAFETY: 返回值是本函数的新引用。
            unsafe { instance.release_object(value.as_ptr()) };
        }
        Err(error) => {
            report_unraisable_error(instance, error, "Exception ignored while closing generator");
        }
    }
}

/// **把异常送进非生成器被委托对象的 `throw` 协议**（round 42）。返回外层生成器的结果。
/// `GeneratorExit` 不走 `throw`：参照只先关闭被委托对象，再把 `GeneratorExit` 抛进外层。
pub(crate) fn throw_into_non_generator(
    instance: &Instance,
    generator: NonNull<Header>,
    target: NonNull<Header>,
    args: &[NonNull<Header>],
    exception: NonNull<Header>,
) -> Result<GeneratorOutcome, ExecError> {
    // SAFETY: exception 是存活对象。
    let exception_type = unsafe { exception.as_ref() }.ty();
    let generator_exit = instance
        .hot_type(HotId::GeneratorExit)
        .expect("GeneratorExit 已登记");
    if instance.is_subtype(exception_type, generator_exit) {
        close_delegated_target(instance, generator, target);
        return resume_generator_with_raise(instance, generator, exception);
    }
    let method = match crate::executor::attribute_optional_protocol(instance, target, "throw") {
        Ok(Some(method)) => method,
        Ok(None) => return resume_generator_with_raise(instance, generator, exception),
        Err(error) => return Err(error),
    };
    // SAFETY: generator 由调用方保证存活。
    let object = unsafe { &*generator.as_ptr().cast::<GeneratorObject>() };
    let previous = object.running();
    object.set_running(true);
    let outcome = crate::executor::call::call_value(instance, method, args, &[]);
    object.set_running(previous);
    // SAFETY: method 是本函数的新引用。
    unsafe { instance.release_object(method.as_ptr()) };
    match outcome {
        Ok(value) => Ok(GeneratorOutcome::Yielded(value)),
        Err(ExecError::Raised { exception: raised }) => {
            // SAFETY: raised 是存活对象。
            let raised_type = unsafe { raised.get().as_ref() }.ty();
            let stop_iteration = instance
                .hot_type(HotId::StopIteration)
                .expect("StopIteration 已登记");
            if instance.is_subtype(raised_type, stop_iteration) {
                let value = take_stop_iteration_value(instance, raised);
                complete_yield_from(instance, generator, value)
            } else {
                let pointer = raised.get();
                let result = resume_generator_with_raise(instance, generator, pointer);
                raised.discard();
                result
            }
        }
        Err(other) => Err(other),
    }
}
