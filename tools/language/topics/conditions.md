Conditions that compare numbers and sets, join other conditions, or ask about all places, pieces or players. The ones that begin with `is` are in conditions-is.md. The signs have names too, which mean the same: `equals`, `notEqual`, `gt`, `ge`, `lt`, `le`.

A piece at a place is asked for by number: `(= (what at:(to)) (id "King" Next))`. A player is asked for with `(is Enemy (who at:(to)))` or `(= (who at:(to)) (mover))`.
