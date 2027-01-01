from manim import *
from datetime import timedelta

class Horloge(VGroup):
    def __init__(self, r=2.5, **kw):
        super().__init__(**kw)
        self.r = r
        self.t = ValueTracker(0)
        cadran = Circle(r, stroke_width=8, color=WHITE)
        marques = VGroup(*[Line(ORIGIN, (0.35 if k % 5 == 0 else 0.15) * UP, stroke_width=6 if k % 5 == 0 else 2).shift((r - (0.45 if k % 5 == 0 else 0.25)) * UP).rotate(-k * TAU / 60, about_point=ORIGIN) for k in range(60)])
        chiffres = VGroup(*[Text(str(h), font_size=30).move_to(0.68 * r * np.array([np.sin(h * TAU / 12), np.cos(h * TAU / 12), 0])) for h in range(1, 13)])
        self.aiguilles = VGroup(*[Line(ORIGIN, l * r * UP, stroke_width=w, color=c, cap_style=CapStyleType.ROUND) for l, w, c in ((0.45, 12, WHITE), (0.7, 8, WHITE), (0.8, 3, RED))])
        self.add(cadran, marques, chiffres, self.aiguilles, Dot(radius=0.1, color=RED))
        for a, p in zip(self.aiguilles, (43200, 3600, 60)):
            a.angle = 0
            a.add_updater(self.tourne(p))

    def tourne(self, periode):
        def f(a):
            b = -TAU * self.t.get_value() / periode
            a.rotate(b - a.angle, about_point=self[0].get_center())
            a.angle = b
        return f

class Temps(Scene):
    def construct(self):
        h = Horloge()
        self.play(Create(h[0]), LaggedStart(*[FadeIn(m) for m in h[1]], lag_ratio=0.02), FadeIn(h[2:]))
        ecran = always_redraw(lambda: Text(str(timedelta(seconds=int(h.t.get_value()))), font="Monospace", font_size=40).to_edge(DOWN))
        self.add(h, ecran)
        self.play(h.t.animate.set_value(3 * 3600 + 25 * 60 + 40), run_time=4)
        self.play(h.animate.shift(3 * LEFT), run_time=1)
        self.play(h.t.animate.increment_value(30), run_time=2, rate_func=linear)
        a = AnnularSector(1.2, 2, angle=PI / 2, start_angle=0, fill_opacity=0.7).set_color([RED, YELLOW, GREEN]).shift(3 * RIGHT)
        b = ArcPolygon([2, -2, 0], [4, -2, 0], [3, -0.6, 0], arc_config={"radius": 1.6, "color": TEAL}, fill_opacity=0.4)
        self.play(FadeIn(a), Create(b))
        self.play(Rotating(a, radians=TAU, about_point=3 * RIGHT, run_time=2), b.animate.set_stroke(width=12))
        self.wait(0.3)
