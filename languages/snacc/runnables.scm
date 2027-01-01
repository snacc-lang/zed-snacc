; Where a program starts.
((file
  (definition
    name: (name) @run
    value: (function)))
  (#eq? @run "main")
  (#set! tag snacc-main))

((file
  (attributed
    (definition
      name: (name) @run
      value: (function))))
  (#eq? @run "main")
  (#set! tag snacc-main))

; A test whose name is plain text. One with escapes in it gets no button, as it cannot be passed on as it is.
((test
  name: (string
    .
    (text) @run @SNACC_TEST
    .))
  (#set! tag snacc-test))
