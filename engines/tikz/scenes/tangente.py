from manim import *


class SecanteTangente(Scene):
    """La sécante (AM) devient la tangente quand M rejoint A."""

    def construct(self):
        axes = Axes(x_range=[-0.5, 4.5, 1], y_range=[-0.5, 5.5, 1], x_length=7.2, y_length=6.4, axis_config={"include_numbers": True, "font_size": 28}).to_edge(LEFT, buff=0.5)
        f = lambda x: 0.25 * x**2 + 0.75
        a = 1.5
        h = ValueTracker(2.3)
        courbe = axes.plot(f, x_range=[-0.4, 4.2], color=BLUE, stroke_width=5)
        nom = axes.get_graph_label(courbe, r"\mathcal{C}_f", x_val=4.1, direction=UL)
        pt_a = Dot(axes.c2p(a, f(a)))
        nom_a = MathTex("A").next_to(pt_a, UL, buff=0.1)
        pt_m = always_redraw(lambda: Dot(axes.c2p(a + h.get_value(), f(a + h.get_value())), color=ORANGE))
        nom_m = always_redraw(lambda: MathTex("M", color=ORANGE).next_to(pt_m, DR, buff=0.1))

        def droite():
            pente = (f(a + h.get_value()) - f(a)) / h.get_value()
            return axes.plot(lambda x: f(a) + pente * (x - a), x_range=[0, 4.4], color=ORANGE)

        secante = always_redraw(droite)
        ecarts = always_redraw(lambda: VGroup(
            DashedLine(axes.c2p(a, f(a)), axes.c2p(a + h.get_value(), f(a)), color=GRAY),
            DashedLine(axes.c2p(a + h.get_value(), f(a)), axes.c2p(a + h.get_value(), f(a + h.get_value())), color=GRAY),
        ))

        self.next_section("Une courbe et l'un de ses points, A.")
        self.play(Create(axes), run_time=1.5)
        self.play(Create(courbe), FadeIn(nom), run_time=1.5)
        self.play(GrowFromCenter(pt_a), Write(nom_a))

        self.next_section("La droite (AM) a pour pente le taux de variation entre A et M.")
        taux = MathTex(r"\frac{f(a+h)-f(a)}{h}", "=").shift(3.4 * RIGHT + 1.6 * UP)
        valeur = DecimalNumber(0, num_decimal_places=3, color=ORANGE).add_updater(lambda m: m.set_value((f(a + h.get_value()) - f(a)) / h.get_value()).next_to(taux, RIGHT))
        ligne_h = VGroup(MathTex("h ="), DecimalNumber(2.3, num_decimal_places=3)).arrange(RIGHT, buff=0.15).next_to(taux, UP, buff=0.6, aligned_edge=LEFT)
        ligne_h[1].add_updater(lambda m: m.set_value(h.get_value()))
        self.play(FadeIn(pt_m, nom_m), Create(secante), FadeIn(ecarts))
        self.play(Write(taux), FadeIn(valeur, ligne_h))
        self.wait(0.5)

        self.next_section("M se rapproche de A : la pente se stabilise.")
        self.play(h.animate.set_value(0.001), run_time=5, rate_func=rate_functions.ease_in_out_cubic)
        self.wait(0.3)

        self.next_section("La limite est le nombre dérivé, pente de la tangente en A.")
        limite = MathTex("f'(a)", "=", r"\lim_{h\to 0}", r"\frac{f(a+h)-f(a)}{h}", "=", r"\frac{3}{4}").scale(0.85).shift(3.55 * RIGHT + 0.6 * DOWN)
        limite[5].set_color(ORANGE)
        self.play(TransformMatchingTex(taux.copy(), limite), run_time=1.6)
        self.play(Create(SurroundingRectangle(limite, color=ORANGE, buff=0.2)))
        self.wait()
