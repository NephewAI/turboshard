# Lists functions, impls and files over the thresholds passed in $limits,
# as tab-separated fields.
def over($metric; $value; $limit):
  select($value > $limit)
  | [$metric, ($value | if . == floor then floor else . end), $limit];

. as $unit
| (
    (.. | objects | select(.kind? == "function")) as $fn
    | (
        over(
          "cognitive complexity";
          $fn.metrics.cognitive.sum;
          $limits.cognitive
        ),
        over(
          "cyclomatic complexity";
          $fn.metrics.cyclomatic.sum;
          $limits.cyclomatic
        ),
        over(
          "arguments";
          $fn.metrics.nargs.total_functions;
          $limits.arguments
        ),
        over("exits"; $fn.metrics.nexits.sum; $limits.exits)
      )
    | ["\($unit.name):\($fn.start_line)", $fn.name] + .
  ),
  (
    (.. | objects | select(.kind? == "impl" or .kind? == "trait")) as $block
    | over(
        "methods";
        [$block.spaces[] | select(.kind == "function")] | length;
        $limits.methods
      )
    | ["\($unit.name):\($block.start_line)", $block.name] + .
  ),
  (
    over(
      "average cognitive complexity";
      $unit.metrics.cognitive.average;
      $limits.averageCognitive
    )
    | [$unit.name, "file"] + .
  ),
  (
    over(
      "functions per file";
      $unit.metrics.nom.functions;
      $limits.functionsPerFile
    )
    | [$unit.name, "file"] + .
  ),
  (
    over("code lines per file"; $unit.metrics.loc.ploc; $limits.linesPerFile)
    | [$unit.name, "file"] + .
  )
| @tsv
