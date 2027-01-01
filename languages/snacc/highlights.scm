; What a name is shows by where it stands. Where that is not enough, the server knows (`snacc lsp`).
; Of two that fit, the later one counts.

(comment) @comment
(string) @string
(character) @string
(escape) @string.escape
(inside ["{" "}"] @punctuation.special)
(number) @number

(name) @variable
(self) @variable.special
(blank) @variable
(capital) @constructor
(module) @namespace
(path (name) @namespace)
(path (capital) @type)
(paths (capital) @type)
(use name: (name) @namespace)
(audience (viewer (name) @namespace))

(field name: (name) @property)
(picked by: (name) @property)
(item name: (name) @property)
(item_pattern name: (name) @property)
(part name: (name) @property)
(parameter name: (name) @variable.parameter)
(value_parameter name: (name) @variable.parameter)

(named_type [(name) (capital)] @type)
(type_definition name: (_) @type)
(type_parameter name: (capital) @type)
(addition type: (_) @type)
(variant name: (capital) @constructor)
; `T is List(I)` asks what a type is.
(fits value: (capital) @type pattern: (shape (capital) @type))

(definition name: (name) @function value: (function))
(let left: (name) @function value: (function))
(requirement name: (name) @function type: (arrow_type))
(call function: (name) @function)
(call function: (field name: (name) @function))

(attribute "@" @attribute)
(early "@" @operator)
(picked "@" @operator)

(sign) @operator
(binary operator: _ @operator)
["if" "else" "is" "for" "while" "in" "return" "use" "mut" "interface" "any" "test" "pub" "priv"] @keyword
[(break) (continue)] @keyword
["and" "or" "not"] @keyword

(negative "-" @operator)
(borrow "&" @operator)
(reference_type "&" @operator)
(parameter "&" @operator)
(type_parameter "+" @operator)
(try "?" @operator)
[":=" "=" "=>" "->" "|"] @operator
["(" ")" "[" "]" "{" "}"] @punctuation.bracket
["," ":" "."] @punctuation.delimiter
(inside ["{" "}"] @punctuation.special)
