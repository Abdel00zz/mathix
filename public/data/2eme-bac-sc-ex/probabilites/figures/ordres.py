#! type animation
#! description {Trois contenus et leurs ordres possibles : trois couleurs différentes donnent six ordres, deux rouges et une verte en donnent trois, trois rouges un seul.}
from manim import *
from itertools import permutations

config.frame_width = 8
config.frame_height = 6.8


class Ordres(Scene):
    def bille(self, c, r=0.23):
        sombre, clair = {"R": (RED_E, RED_B), "V": (GREEN_E, GREEN_B), "B": (BLUE_E, BLUE_B)}[c]
        rond = Circle(radius=r, color=[sombre, clair], fill_opacity=1, stroke_width=0, sheen_direction=UL)
        return VGroup(rond, Tex(c, font_size=84 * r, color=WHITE).set_background_stroke(BLACK, 4, 0.5))

    def construct(self):
        colonnes = {"RVB": -2.62, "RRV": 0, "RRR": 2.62}
        sol, haut = -1.2, 0.72

        def carte(x, k):
            return RoundedRectangle(width=1.86, height=0.62, corner_radius=0.12, color=GRAY_C, stroke_width=2, fill_color="#10161c", fill_opacity=1).move_to([x, sol + haut * k, 0])

        def ligne(mot, x, k):
            return VGroup(*[self.bille(c).move_to([x + 0.56 * (i - 1), sol + haut * k, 0]) for i, c in enumerate(mot)])

        mains = VGroup(*[Circle(radius=0.68, color=YELLOW, stroke_width=3.5).move_to([x, -2.58, 0]) for x in colonnes.values()])
        tas = {m: VGroup(*[self.bille(c, 0.25).move_to([x + d[0], -2.58 + d[1], 0]) for c, d in zip(m, [(0, 0.3), (-0.27, -0.17), (0.27, -0.17)])]) for m, x in colonnes.items()}
        self.add(mains[0], tas["RVB"])

        self.next_section("Trois couleurs différentes : on cherche tous les ordres.")
        x = colonnes["RVB"]
        piles = {m: VGroup() for m in colonnes}
        for k, m in enumerate(["RVB", "RBV", "VRB", "VBR", "BRV", "BVR"]):
            c, l = carte(x, k), ligne(m, x, k)
            piles["RVB"].add(VGroup(c, l))
            source = VGroup(*[tas["RVB"]["RVB".find(q)] for q in m])
            self.play(FadeIn(c), TransformFromCopy(source, l), run_time=0.7 if k < 2 else 0.45)

        self.next_section("Deux rouges et une verte : seule \\textbf{la place de la verte} compte.")
        x = colonnes["RRV"]
        self.play(Create(mains[1]), FadeIn(tas["RRV"]), run_time=0.7)
        c, l = carte(x, 0), ligne("VRR", x, 0)
        source = VGroup(tas["RRV"][2], tas["RRV"][0], tas["RRV"][1])
        self.play(FadeIn(c), TransformFromCopy(source, l), run_time=0.8)
        piles["RRV"].add(VGroup(c, l))
        for k in (1, 2):
            avant = piles["RRV"][k - 1][1]
            c, l = carte(x, k), avant.copy().shift([0, haut, 0])
            self.play(FadeIn(c), TransformFromCopy(avant, l), run_time=0.5)
            # La verte échange sa place avec sa voisine.
            v, r = l[0], l[k]
            pv, pr = v.get_center(), r.get_center()
            self.play(v.animate(path_arc=-2.2).move_to(pr), r.animate(path_arc=-2.2).move_to(pv), run_time=0.9)
            piles["RRV"].add(VGroup(c, l))

        self.next_section("Trois rouges : échanger deux rouges \\textbf{ne se voit pas}. Un seul ordre.")
        x = colonnes["RRR"]
        self.play(Create(mains[2]), FadeIn(tas["RRR"]), run_time=0.7)
        c, l = carte(x, 0), ligne("RRR", x, 0)
        self.play(FadeIn(c), TransformFromCopy(tas["RRR"], l), run_time=0.8)
        a, b = l[0], l[2]
        self.play(a.animate(path_arc=-2).move_to(b), b.animate(path_arc=-2).move_to(a), run_time=1.1)
        piles["RRR"].add(VGroup(c, l))

        self.next_section("\\bleu{Plus les boules \\textbf{se ressemblent}, moins il y a d’ordres.}")
        for m in colonnes:
            self.play(Create(SurroundingRectangle(piles[m], color=YELLOW, buff=0.09, corner_radius=0.16, stroke_width=3)), run_time=0.6)
        self.wait(0.4)
