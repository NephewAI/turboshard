# Gives each function its own sums, without the items inside its wrapper.
def own:
  if type == "object" then
    (if .kind == "function" then
       reduce ("cyclomatic", "cognitive", "nexits") as $m (.;
         .metrics[$m].sum -= ([.spaces[]? | .metrics[$m].sum] | add // 0))
     else . end)
    | (.spaces[]? |= own)
  else . end;
own
