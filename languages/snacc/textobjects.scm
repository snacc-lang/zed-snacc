(definition
  value: (function
    body: (block
      "{"
      (_)* @function.inside
      "}"))) @function.around

(test
  body: (block
    "{"
    (_)* @function.inside
    "}")) @function.around

(type_definition) @class.around

(addition
  (members
    "{"
    (_)* @class.inside
    "}")) @class.around

(comment)+ @comment.around
