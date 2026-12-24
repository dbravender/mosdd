"""Run a verified Dafny model against the trial's line-oriented test grid."""
from pathlib import Path
import subprocess
import sys
import tempfile


def evaluate(name, line):
    if name == "laws":
        return "".join(model.Clean(Seq(line)))

    xs = list(map(int, line.split()))
    if name == "inventory":
        day, quality, conjured = xs
        return model.NextQuality(quality, day, bool(conjured))
    if name == "checkout":
        return model.Sets(Seq(xs))
    if name == "decoder":
        rows = Seq(pair.__getitem__ for pair in zip(xs[4::2], xs[5::2]))
        return model.Score(1, lambda a, b: xs[2*a + b], rows, -1)
    if name == "crdt":
        events = Seq(Event(*xs[i:i+3]) for i in range(0, len(xs), 3))
        return list(model.Run(events))
    if name == "merge":
        n, m, *lines = xs
        return list(model.Run(Seq(lines[:n]), Seq(lines[n:n+m]), Seq(lines[n+m:])))
    if name == "recurrence":
        y, m, d, step, clamp, *excluded = xs
        return list(model.Run(12*y + m - 1, d, step, 14, bool(clamp), Seq(excluded)))
    raise ValueError(name)


if __name__ == "__main__":
    source = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["dafny", "build", "-t:py", str(source), "-o", "grid"],
                       cwd=tmp, stdout=sys.stderr, check=True)
        sys.path.insert(0, str(Path(tmp, "grid-py")))
        from _dafny import Seq
        from module_ import default__ as model
        if source.stem == "crdt":
            from module_ import Event_Event as Event
        for row in sys.stdin:
            print(evaluate(source.stem, row.rstrip("\n")))
