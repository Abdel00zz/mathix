from manim import *


class SommesDeRiemann(Scene):
    """L'aire sous la courbe, approchée par des rectangles de plus en plus fins."""

    def construct(self):
        axes = Axes(x_range=[0, 3.4, 1], y_range=[0, 5, 1], x_length=8, y_length=5, axis_config={"include_numbers": True}).to_edge(DOWN, buff=0.6).shift(2 * LEFT)
        f = lambda x: 0.5 * x**2 + 0.4
        courbe = axes.plot(f, x_range=[0, 3.1], color=BLUE, stroke_width=5)

        self.next_section("On cherche l'aire sous la courbe entre 0 et 3.")
        self.play(Create(axes), run_time=1.4)
        self.play(Create(courbe))
        aire = axes.get_area(courbe, x_range=(0, 3), color=BLUE, opacity=0.25)
        self.play(FadeIn(aire))
        titre = MathTex(r"\int_0^3 \left(\frac{x^2}{2}+0{,}4\right)dx").to_corner(UL)
        self.play(Write(titre))
        self.play(FadeOut(aire))

        self.next_section("Des rectangles l'approchent par défaut.")
        def rectangles(n):
            return axes.get_riemann_rectangles(courbe, x_range=[0, 3], dx=3 / n, input_sample_type="left", color=[TEAL, GREEN], fill_opacity=0.65, stroke_width=min(1, 12 / n))
        def somme(n):
            return sum(f(3 * k / n) * 3 / n for k in range(n))
        rects = rectangles(3)
        lecture = VGroup(MathTex("n ="), Integer(3), MathTex(r"S_n \approx"), DecimalNumber(somme(3), num_decimal_places=3)).arrange_in_grid(2, 2, buff=0.25, col_alignments="rl").to_edge(RIGHT, buff=0.8).shift(UP)
        lecture[3].set_color(GREEN)
        self.play(LaggedStart(*[GrowFromEdge(r, DOWN) for r in rects], lag_ratio=0.2), FadeIn(lecture))
        self.wait(0.4)

        self.next_section("Plus ils sont fins, plus la somme est proche de l'aire.")
        for n in [6, 12, 24, 48, 96]:
            self.play(Transform(rects, rectangles(n)), ChangeDecimalToValue(lecture[1], n), ChangeDecimalToValue(lecture[3], somme(n)), run_time=1.2)
            self.wait(0.15)

        self.next_section("La limite de ces sommes est l'intégrale : 5,7.")
        egal = MathTex("=", "5{,}7").next_to(titre, RIGHT)
        egal[1].set_color(GREEN)
        self.play(Transform(rects, VGroup(aire.set_color(GREEN))), Write(egal))
        self.play(Circumscribe(egal[1], color=ORANGE))
        self.wait()
