# Emits each doctest as NUL-separated name and text, as rustdoc wraps it.
if .format_version != 2 then
  error("rustdoc doctest format \(.format_version) is not 2")
else
  .doctests[] | . as $t
  | ($t.doctest_code.wrapper // {before: "", after: ""}) as $w
  | ($t.file | gsub("/"; "%")) as $file
  | "\($file):\($t.line).rs\u0000"
    + $w.before + $t.doctest_code.code + $w.after + "\u0000"
end
