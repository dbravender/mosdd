"""Minimum-cost Viterbi decoding with lexicographic tie breaking."""
import json
import sys


# @spec:input
def decode(observations, moves):
    if not isinstance(moves, list) or not moves or not isinstance(observations, list):
        raise ValueError("expected observation rows and a nonempty move matrix")
    states = range(len(moves))
    for matrix in (moves, observations):
        for row in matrix:
            if (not isinstance(row, list) or len(row) != len(states)
                    or any(type(x) is not int or x < 0 for x in row)):
                raise ValueError(f"expected rows of {len(states)} nonnegative integers")
    if not observations:
        return 0, []

    # @spec:score @spec:scale
    # suffix[j] includes the observation at j, but no incoming move.
    suffix = observations[-1]
    decisions = []
    for row in reversed(observations[:-1]):
        # @spec:ties
        choices = [min((moves[i][j] + suffix[j], j) for j in states) for i in states]
        decisions.append([j for _, j in choices])
        suffix = [row[i] + choices[i][0] for i in states]

    cost, first = min((suffix[i], i) for i in states)
    route = [first]
    for step in reversed(decisions):
        route.append(step[route[-1]])
    return cost, route


# @spec:cli
if __name__ == "__main__":
    try:
        data = json.load(sys.stdin)
        if not isinstance(data, dict) or data.keys() != {"observations", "moves"}:
            raise ValueError("expected exactly observations and moves")
        cost, route = decode(**data)
        print(json.dumps({"cost": cost, "route": route}))
    except ValueError as error:
        print(f"decoder: {error}", file=sys.stderr)
        sys.exit(2)
