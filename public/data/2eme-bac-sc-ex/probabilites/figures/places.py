#! type animation
#! description {Cinq lancers francs, deux réussis. Les deux paniers changent de place : dix lignes différentes, toutes avec deux réussites et trois échecs.}
from manim import *
from itertools import combinations

config.frame_width = 8
config.frame_height = 6


class Places(Scene):
    def ballon(self, reussi, r=0.25):
        if reussi:
            g = VGroup(Circle(radius=r, color=[ORANGE, "#ffb27a"], fill_opacity=1, stroke_width=0, sheen_direction=UL))
            g.add(Line([0, -r, 0], [0, r, 0], color=BLACK, stroke_width=2), Line([-r, 0, 0], [r, 0, 0], color=BLACK, stroke_width=2))
            return g
        return VGroup(DashedVMobject(Circle(radius=r * 0.94, color=GRAY_B, stroke_width=2.5), num_dashes=12))

    def ligne(self, places, x, y, pas=0.62, r=0.25):
        return VGroup(*[self.ballon(k in places, r).move_to([x + pas * (k - 2), y, 0]) for k in range(5)])

    def construct(self):
        premiere = self.ligne((0, 1), 0, 0, 1.25, 0.5)

        vides = self.ligne((), 0, 0, 1.25, 0.5)
        self.add(vides)
        self.next_section("Cinq lancers francs : deux \\textbf{réussis}, trois \\textbf{manqués}.")
        self.play(LaggedStart(*[AnimationGroup(FadeOut(vides[k]), GrowFromCenter(premiere[k])) for k in range(2)], lag_ratio=0.6), run_time=1.6)
        self.play(LaggedStart(*[Indicate(vides[k], color=GRAY_A, scale_factor=1.12) for k in range(2, 5)], lag_ratio=0.4), run_time=1.4)
        self.remove(vides)
        self.add(premiere)

        self.next_section("Les deux réussites \\textbf{changent de place}.")
        tous = list(combinations(range(5), 2))
        lieux = [(-2.02 + 4.04 * (k // 5), 2.2 - 1.1 * (k % 5)) for k in range(10)]
        lignes = [self.ligne(p, *q) for p, q in zip(tous, lieux)]
        self.play(ReplacementTransform(premiere, lignes[0]), run_time=1)
        for k in range(1, 10):
            a, z = tous[k - 1], tous[k]
            autres = lambda p: [q for q in range(5) if q not in p]
            # Chaque ballon garde son rôle et rejoint sa nouvelle place.
            depart = VGroup(*[lignes[k - 1][q] for q in list(a) + autres(a)])
            fin = VGroup(*[lignes[k][q] for q in list(z) + autres(z)])
            self.play(TransformFromCopy(depart, fin, path_arc=0.6), run_time=0.8 if k < 3 else 0.45)
        self.wait(0.3)

        self.next_section("Chaque ligne a deux réussites et trois échecs : \\textbf{même chance}.")
        cadres = VGroup(*[SurroundingRectangle(l, color=YELLOW, buff=0.1, corner_radius=0.12, stroke_width=3) for l in lignes])
        self.play(LaggedStart(*[Create(c) for c in cadres], lag_ratio=0.12), run_time=2)

        self.next_section("\\bleu{La chance d’une ligne, \\textbf{fois} le nombre de lignes.}")
        self.play(*[c.animate.set_stroke(YELLOW, 1.5, 0.35) for c in cadres[1:]], cadres[0].animate.set_glow(0.2, 0.7), run_time=0.8)
        self.play(*[c.animate.set_stroke(YELLOW, 3, 1) for c in cadres[1:]], run_time=0.9)
        self.wait(0.3)
