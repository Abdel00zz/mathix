from manim import *
from collections import deque, defaultdict
from dataclasses import dataclass, field
from functools import partial, lru_cache
import itertools as it
@dataclass
class Noeud:
    val: int
    gauche: "Noeud" = None
    droite: "Noeud" = None
    pos: np.ndarray = field(default_factory=lambda: np.zeros(3))
class Arbre:
    def __init__(self): self.racine = None; self.taille = 0
    def insere(self, v):
        def rec(n):
            if n is None: self.taille += 1; return Noeud(v)
            if v < n.val: n.gauche = rec(n.gauche)
            elif v > n.val: n.droite = rec(n.droite)
            return n
        self.racine = rec(self.racine)
        return self
    def __iter__(self):
        def va(n):
            if n:
                yield from va(n.gauche)
                yield n
                yield from va(n.droite)
        return va(self.racine)
    def __len__(self): return self.taille
class S(Scene):
    def construct(self):
        a = Arbre()
        for v in [50, 30, 70, 20, 40, 60, 80, 35]: a.insere(v)
        print(len(a), [n.val for n in a])
        def place(n, x, y, dx):
            if n is None: return
            n.pos = np.array([x, y, 0])
            place(n.gauche, x - dx, y - 1.3, dx / 2); place(n.droite, x + dx, y - 1.3, dx / 2)
        place(a.racine, 0, 3, 3)
        ronds, traits = {}, VGroup()
        for n in a:
            ronds[n.val] = VGroup(Circle(0.35, color=BLUE, fill_opacity=1, fill_color=WHITE), Text(str(n.val), font_size=22)).move_to(n.pos)
            for e in (n.gauche, n.droite):
                if e: traits.add(Line(n.pos, e.pos, z_index=-1))
        self.play(LaggedStart(*[Create(t) for t in traits], lag_ratio=0.1), LaggedStartMap(FadeIn, VGroup(*ronds.values()), lag_ratio=0.1))
        file, ordre = deque([a.racine]), []
        while file:
            n = file.popleft(); ordre.append(n.val)
            self.play(ronds[n.val][0].animate.set_fill(YELLOW, 1), run_time=0.3)
            file.extend(e for e in (n.gauche, n.droite) if e is not None)
        print(ordre)
        self.play(*map(FadeOut, self.mobjects))
