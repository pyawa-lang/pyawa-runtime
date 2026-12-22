# SPDX-FileCopyrightText: 2026 hyhpdyr
# SPDX-License-Identifier: MIT OR Apache-2.0
# round 50：format 规格的分组符冲突与非法说明符诊断（含对象类型、原规格文本）。
def error(value, spec):
    try:
        format(value, spec)
    except Exception as problem:
        return type(problem).__name__ + "|" + str(problem)
    return "ok"


a = (
    error(1, ",,") == "ValueError|Cannot specify ',' with ','."
    and error(1, "__") == "ValueError|Cannot specify '_' with '_'."
)
b = (
    error(1, ",_") == "ValueError|Cannot specify both ',' and '_'."
    and error(1, "_,",) == "ValueError|Cannot specify both ',' and '_'."
    and error(1, ",_f") == "ValueError|Cannot specify both ',' and '_'."
    and error(1, "_,f") == "ValueError|Cannot specify both ',' and '_'."
    and error(1.1, ".,_f") == "ValueError|Cannot specify both ',' and '_'."
    and error(1.1, "._,f") == "ValueError|Cannot specify both ',' and '_'."
    and error(1.1, ".__") == "ValueError|Unknown format code '_' for object of type 'float'"
    and error(1.1, ".2,,") == "ValueError|Unknown format code ',' for object of type 'float'"
)
c = (
    error(1, "%M") == "ValueError|Invalid format specifier '%M' for object of type 'int'"
    and error(1.0, "%M") == "ValueError|Invalid format specifier '%M' for object of type 'float'"
    and error("x", "%M") == "ValueError|Invalid format specifier '%M' for object of type 'str'"
    and error("x", "ЫйЯЧ") == "ValueError|Invalid format specifier 'ЫйЯЧ' for object of type 'str'"
)
d = (
    format(1234567, ",d") == "1,234,567"
    and format(1234567, "_d") == "1_234_567"
    and format(1234.5, ",.2f") == "1,234.50"
    and format(1234.5, "_.2f") == "1_234.50"
    and format(1234567, ",") == "1,234,567"
    and format(1234567, "_") == "1_234_567"
)
