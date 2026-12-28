#! type animation
#! description {Un arbre dont chaque nœud montre l’urne. Une boule sort et reste dehors : au second tirage, les deux urnes ne sont plus les mêmes.}
from manim import *

config.frame_width = 8
config.frame_height = 6.4


class Urnes(Scene):
    def bille(self, c, r=0.17):
        sombre, clair = {"R": (RED_E, RED_B), "V": (GREEN_E, GREEN_B)}[c]
        rond = Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL)
        return VGroup(rond, Tex(c, font_size=84 * r, color=WHITE).set_background_stroke(BLACK, 4, 0.5))

    def urne(self, contenu, p):
        """Une urne centrée en p et ses boules, rangées par trois."""
        verre = VMobject(color=GRAY_A, stroke_width=3.5).set_points_as_corners([[-0.72, 0.5, 0], [-0.64, -0.5, 0], [0.64, -0.5, 0], [0.72, 0.5, 0]])
        lieux = [(-0.4, -0.29), (0, -0.29), (0.4, -0.29), (-0.2, 0.08), (0.2, 0.08)]
        return VGroup(verre, *[self.bille(c).move_to([x, y, 0]) for c, (x, y) in zip(contenu, lieux)]).move_to(p)

    def construct(self):
        d, h, b = [-3.05, 0, 0], [0.05, 1.65, 0], [0.05, -1.65, 0]
        depart = self.urne("RRRVV", d)
        titres = VGroup(Tex("premier tirage", font_size=30, color=GRAY_A).move_to([-1.5, 2.85, 0]), Tex("second tirage", font_size=30, color=GRAY_A).move_to([1.95, 2.85, 0]))

        def branche(a, z, c, l=5):
            return Line(a, z, color=RED if c == "R" else GREEN, stroke_width=l)

        def arrivee(p, c):
            return self.bille(c, 0.3).move_to(p)

        self.add(depart, titres[0])
        self.next_section("Trois rouges et deux vertes. Une boule sort et \\textbf{reste dehors}.")
        n1 = [arrivee([-1.3, 1.65, 0], "R"), arrivee([-1.3, -1.65, 0], "V")]
        v1 = [branche([-2.25, 0.2, 0], [-1.52, 1.36, 0], "R", 7), branche([-2.25, -0.2, 0], [-1.52, -1.36, 0], "V", 5)]
        self.play(Create(v1[0]), TransformFromCopy(depart[1], n1[0]), run_time=1.1)
        self.play(Create(v1[1]), TransformFromCopy(depart[4], n1[1]), run_time=1.1)

        self.next_section("Rouge sortie : il manque une \\textbf{rouge}. Verte sortie : il manque une \\textbf{verte}.")
        uh, ub = self.urne("RRVV", h), self.urne("RRRV", b)
        self.play(TransformFromCopy(VGroup(depart[0], depart[1], depart[2], depart[4], depart[5]), uh), run_time=1.4)
        self.play(TransformFromCopy(VGroup(depart[0], depart[1], depart[2], depart[3], depart[4]), ub), run_time=1.4)

        self.next_section("Au second tirage, chaque urne donne \\textbf{ses propres chances}.")
        self.play(FadeIn(titres[1]), run_time=0.3)
        for u, y, larg in ((uh, 1.65, (5, 5)), (ub, -1.65, (8, 3))):
            hr, hv = arrivee([2.75, y + 0.65, 0], "R"), arrivee([2.75, y - 0.65, 0], "V")
            br, bv = branche([0.9, y + 0.12, 0], [2.42, y + 0.58, 0], "R", larg[0]), branche([0.9, y - 0.12, 0], [2.42, y - 0.58, 0], "V", larg[1])
            self.play(Create(br), Create(bv), TransformFromCopy(u[1], hr), TransformFromCopy(u[-1], hv), run_time=1.3)

        self.next_section("\\bleu{Une branche se lit dans l’urne \\textbf{d’où elle part}.}")
        for u in (depart, uh, ub):
            self.play(Circumscribe(u, color=YELLOW, buff=0.1), run_time=0.9)
        self.wait(0.3)
