# Lists each doctest over the line cap, counting hidden lines too.
.doctests[]
| ([.original_code | split("\n")[] | select(test("\\S"))] | length) as $lines
| select($lines > $limit)
| ["\(.file):\(.line)", .name, "lines", $lines, $limit]
| @tsv
