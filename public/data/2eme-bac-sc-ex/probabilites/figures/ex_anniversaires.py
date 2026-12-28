#! type animation
#! description {Un calendrier de douze mois. Des personnes posent chacune un point sur leur jour. Le calendrier est presque vide quand deux points tombent sur le même jour.}
from manim import *
import random

config.frame_width = 8
config.frame_height = 5


class Anniversaires(Scene):
    def construct(self):
        mois = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        c = 0.235
        lieu = lambda m, j: np.array([c * (j - 15), 1.85 - 0.335 * m, 0])
        jours = [(m, j) for m in range(12) for j in range(mois[m])]
        self.add(VGroup(*[Square(side_length=c * 0.84, stroke_width=0, fill_color=BLUE_E, fill_opacity=0.55).move_to(lieu(*q)) for q in jours]))

        # Une suite de dates tirées au sort, coupée à la première coïncidence.
        random.seed(12)
        dates = []
        while True:
            q = random.randint(0, 364)
            double = q in dates
            dates.append(q)
            if double:
                break

        def point(q):
            return Dot(lieu(*jours[q]), radius=0.105, color=YELLOW)

        points = [point(q) for q in dates]
        self.next_section("Chaque personne pose un point sur \\textbf{son jour}.")
        self.play(LaggedStart(*[FadeIn(p, shift=0.5 * DOWN) for p in points[:4]], lag_ratio=0.7), run_time=2.4)

        self.next_section("Le calendrier reste \\textbf{presque vide}.")
        self.play(LaggedStart(*[FadeIn(p, shift=0.5 * DOWN) for p in points[4:-1]], lag_ratio=0.5), run_time=2.8)
        self.wait(0.4)

        self.next_section("Pourtant, un point tombe déjà sur un jour \\textbf{pris}.")
        self.play(FadeIn(points[-1], shift=1.2 * DOWN), run_time=1)
        self.play(points[-1].animate.scale(1.5).set_color(RED), Flash(points[-1], color=RED, flash_radius=0.35), run_time=0.9)

        self.next_section("\\bleu{Le nouveau venu se compare à \\textbf{tous les autres} : les paires se multiplient vite.}")
        ici = points[-1].get_center()
        liens = VGroup(*[Line(ici, p.get_center(), color=ORANGE, stroke_width=2.5).set_opacity(0.8) for q, p in zip(dates[:-1], points[:-1]) if q != dates[-1]])
        self.play(LaggedStart(*[Create(l) for l in liens], lag_ratio=0.1), run_time=2)
        self.wait(0.3)
