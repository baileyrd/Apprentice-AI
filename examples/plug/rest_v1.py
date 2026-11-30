"""Deterministic v1 negative control and executable wire-contract check."""
import json
import os
import sys

assert sys.argv[1:] == ["17"]
assert "TRIAL_PRIVATE" not in os.environ
awaiting_outcome = False
for line in sys.stdin:
    [(kind, value)] = json.loads(line).items()
    if kind == "sense":
        assert not awaiting_outcome
        assert set(value) == {"view", "offset", "energy"}
        assert set(value["offset"]) == {"x", "y"}
        assert len(value["view"]) == 9
        print('{"act":"Rest"}', flush=True)
        awaiting_outcome = True
    elif kind == "felt":
        assert awaiting_outcome
        assert set(value) == {"event", "energy", "slept"}
        awaiting_outcome = False
    else:
        raise ValueError(f"unexpected event in a silent trial: {kind}")
