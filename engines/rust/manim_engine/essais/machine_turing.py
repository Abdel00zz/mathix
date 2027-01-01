from manim import *
from contextlib import contextmanager
import functools, operator, string, textwrap

def chrono(f):
    @functools.wraps(f)
    def g(self, *a, duree=1, **k):
        self.compte = getattr(self, "compte", 0) + 1
        return f(self, *a, duree=duree, **k)
    return g

class Bande(VGroup):
    def __init__(self, contenu, taille=11, **kw):
        super().__init__(**kw)
        self.symboles = dict(enumerate(contenu))
        self.tete = 0
        self.taille = taille
        self.cases = VGroup(*[Square(0.8, stroke_width=3) for _ in range(taille)]).arrange(RIGHT, buff=0)
        self.lettres = VGroup(*[Text(self.symboles.get(k - taille // 2, "_"), font_size=30).move_to(c) for k, c in enumerate(self.cases)])
        self.add(self.cases, self.lettres)

    def __getitem__(self, k):
        return self.symboles.get(k, "_") if isinstance(k, int) else super().__getitem__(k)

    def __setitem__(self, k, v):
        self.symboles[k] = v

class Turing(Scene):
    REGLES = {("q0", "0"): ("1", 1, "q0"), ("q0", "1"): ("0", 1, "q0"), ("q0", "_"): ("_", -1, "fin")}

    @contextmanager
    def surligne(self, m):
        r = SurroundingRectangle(m, color=YELLOW, buff=0.02, stroke_width=6)
        self.play(FadeIn(r), run_time=0.15)
        try:
            yield r
        finally:
            self.play(FadeOut(r), run_time=0.15)

    @chrono
    def avance(self, bande, tete, *, duree):
        lu = bande[bande.tete]
        ecrit, d, self.etat = self.REGLES[self.etat, lu]
        k = bande.tete + bande.taille // 2
        with self.surligne(bande.cases[k]):
            if ecrit != lu:
                n = Text(ecrit, font_size=30, color=RED).move_to(bande.cases[k])
                self.play(Transform(bande.lettres[k], n), run_time=0.2)
        bande[bande.tete] = ecrit
        bande.tete += d
        self.play(tete.animate.shift(d * 0.8 * RIGHT), run_time=0.2)

    def construct(self):
        self.etat = "q0"
        b = Bande("10110")
        tete = Triangle(fill_opacity=1, color=BLUE).scale(0.25).next_to(b.cases[b.taille // 2], DOWN)
        nom = always_redraw(lambda: Text(f"état : {self.etat}", font_size=28).next_to(tete, DOWN))
        self.play(Create(b), FadeIn(tete), FadeIn(nom))
        while self.etat != "fin":
            self.avance(b, tete)
        mot = "".join(b[k] for k in range(5))
        assert mot == "01001", mot
        total = functools.reduce(operator.add, map(int, mot))
        txt = textwrap.fill(f"Le mot retourné est {mot}. Il contient {total} chiffres un, après {self.compte} pas de la machine.", 34)
        self.play(AddTextLetterByLetter(Text(txt, font_size=28).to_edge(UP)), run_time=2)
        abc = VGroup(*[Text(c, font_size=24) for c in string.ascii_uppercase]).arrange_in_grid(2, 13, buff=0.3).to_edge(DOWN)
        self.play(LaggedStart(*[c.animate(rate_func=there_and_back).shift(0.4 * UP).set_color(YELLOW) for c in abc], lag_ratio=0.05), run_time=2)
        self.wait(0.3)
