from collections import deque

type State = tuple[int, int, int, int]

MOVES = [(1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)]


class Solution:
    def openLock(self, deadends_list: list[str], target_str: str) -> int:
        deadends = {tuple(map(int, dead)) for dead in deadends_list}
        target = tuple(int(c) for c in target_str)
        visited = set()

        now = (0, 0, 0, 0)
        if now in deadends:
            return -1
        q = deque([(now, 0)])
        visited.add(now)

        while q:
            now, d = q.popleft()
            if now == target:
                return d
            for nxt in self.next_states(now, deadends, visited):
                visited.add(nxt)
                q.append((nxt, d + 1))

        return -1

    def next_states(self, now: State, deadends: set[State], visited: set[State]) -> list[State]:
        states = []
        a, b, c, d = now

        for sign in [1, -1]:
            for i, j, k, l in MOVES:
                i, j, k, l = i * sign, j * sign, k * sign, l * sign
                nxt = ((a + i) % 10, (b + j) % 10, (c + k) % 10, (d + l) % 10)
                if nxt in deadends or nxt in visited:
                    continue
                states.append(nxt)

        return states

