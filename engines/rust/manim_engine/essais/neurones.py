from manim import *
from abc import ABC, abstractmethod
from enum import Enum, auto

class Etat(Enum):
    REPOS = auto()
    ACTIF = auto()

class Couche(VGroup, ABC):
    @property
    @abstractmethod
    def couleur(self): ...

    def __init__(self, n, **kw):
        super().__init__(**kw)
        self.etat = Etat.REPOS
        self.neurones = VGroup(*[Circle(0.2, color=self.couleur, stroke_width=3, fill_opacity=0) for _ in range(n)]).arrange(DOWN, buff=0.22)
        self.add(self.neurones)

    def active(self, valeurs):
        self.etat = Etat.ACTIF
        return AnimationGroup(*[c.animate.set_fill(self.couleur, opacity=float(v)) for c, v in zip(self.neurones, valeurs)])

class Entree(Couche):
    couleur = BLUE

class Cachee(Couche):
    @property
    def couleur(self):
        return TEAL if self.etat is Etat.REPOS else GREEN

class Sortie(Couche):
    couleur = RED

class Reseau(Scene):
    def construct(self):
        rng = np.random.default_rng(3)
        couches = [Entree(5), Cachee(7), Cachee(6), Sortie(3)]
        VGroup(*couches).arrange(RIGHT, buff=1.8)
        W = [rng.normal(size=(len(b.neurones), len(a.neurones))) for a, b in zip(couches, couches[1:])]
        liens = VGroup()
        for a, b, w in zip(couches, couches[1:], W):
            g = VGroup()
            for j, y in enumerate(b.neurones):
                for i, x in enumerate(a.neurones):
                    g.add(Line(x.get_right(), y.get_left(), stroke_width=min(4, 1.6 * abs(w[j, i])), stroke_color=BLUE_C if w[j, i] > 0 else RED_C, stroke_opacity=0.7))
            liens.add(g)
        self.play(LaggedStart(*[FadeIn(c, shift=0.3 * UP) for c in couches], lag_ratio=0.2))
        self.play(LaggedStart(*[Create(g, lag_ratio=0.01) for g in liens], lag_ratio=0.4), run_time=2)
        x = rng.uniform(size=5)
        self.play(couches[0].active(x))
        for c, w, g in zip(couches[1:], W, liens):
            x = 1 / (1 + np.exp(-w @ x))
            self.play(ShowPassingFlash(g.copy().set_stroke(YELLOW, 5), time_width=0.5), c.active(x), run_time=1)
        gagnant = int(np.argmax(x))
        self.play(Circumscribe(couches[-1].neurones[gagnant], Circle, color=YELLOW))
        etiquettes = VGroup(*[MathTex(rf"p_{k}={v:.2f}", font_size=30).next_to(c, RIGHT) for k, (c, v) in enumerate(zip(couches[-1].neurones, x))])
        self.play(Write(etiquettes))
        self.wait()
