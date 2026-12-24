"""Read model edits without treating a JSON wrapper as a code requirement."""
import json
import re


def apply(files, answer):
    text = answer.strip()
    if not text:
        raise ValueError("empty response")
    try:
        edits = json.loads(text)
    except json.JSONDecodeError:
        blocks = re.findall(r"```(?:json)?[ \t]*\r?\n(.*?)```", text, re.S | re.I)
        if len(blocks) != 1:
            raise ValueError("expected one unambiguous edit payload") from None
        edits = json.loads(blocks[0])

    if not isinstance(edits, list):
        raise ValueError("expected edits")
    if len(edits) == 3 and all(isinstance(x, str) for x in edits):
        edits = [edits]

    result = files.copy()
    for edit in edits:
        if not isinstance(edit, list) or len(edit) != 3 or not all(isinstance(x, str) for x in edit):
            raise ValueError("incomplete edit")
        name, old, new = edit
        if name not in result or not old or result[name].count(old) != 1:
            raise ValueError("edit must match exactly once in a supplied file")
        result[name] = result[name].replace(old, new)
    if sum(len(v.encode()) for v in result.values()) > 48000:
        raise ValueError("oversize submission")
    return result
