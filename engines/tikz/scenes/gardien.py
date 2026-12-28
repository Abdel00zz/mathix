from manim import *


class Gardien(Scene):
    """Deux penalties, 49 cases de même poids : 23 seconds arrêts, dont 20 doubles arrêts."""

    def construct(self):
        cases = VGroup(*[
            RoundedRectangle(width=0.68, height=0.68, corner_radius=0.08, color=GRAY_C, stroke_width=1.5, fill_color=GRAY_E, fill_opacity=0.35)
            for _ in range(49)
        ]).arrange_in_grid(rows=7, cols=7, buff=0.09).to_edge(RIGHT, buff=0.7)
        case = lambda ligne, colonne: cases[7 * ligne + colonne]

        self.next_section("Premier penalty : le gardien l'arrête quatre fois sur sept.")
        titre = VGroup(MathTex("P(A)", "=", r"\frac{4}{7}"), MathTex("P_A(B)", "=", r"\frac{5}{7}"), MathTex(r"P_{\overline{A}}(B)", "=", r"\frac{1}{7}")).arrange(DOWN, buff=0.35, aligned_edge=LEFT).scale(0.9).to_corner(UL, buff=0.55)
        self.play(LaggedStart(*[FadeIn(c, scale=0.5) for c in cases], lag_ratio=0.02), run_time=1.6)
        colonnes_a = VGroup(*[case(i, j) for j in range(4) for i in range(7)])
        accolade = Brace(VGroup(*[case(0, j) for j in range(4)]), UP, buff=0.12, color=BLUE)
        nom_a = accolade.get_tex("A").set_color(BLUE)
        self.play(Write(titre[0]), LaggedStart(*[c.animate.set_fill(BLUE, 0.18).set_stroke(BLUE_C) for c in colonnes_a], lag_ratio=0.03), GrowFromCenter(accolade), FadeIn(nom_a), run_time=1.8)
        self.wait(0.4)

        self.next_section("Second penalty : cinq fois sur sept après un arrêt, une fois sur sept après un but.")
        doubles = VGroup(*[case(i, j) for i in range(5) for j in range(4)])
        seuls = VGroup(*[case(0, j) for j in range(4, 7)])
        self.play(Write(titre[1]), LaggedStart(*[c.animate.set_fill(BLUE, 1).set_stroke(BLUE) for c in doubles], lag_ratio=0.05), run_time=2)
        self.play(Write(titre[2]), LaggedStart(*[c.animate.set_fill(ORANGE, 1).set_stroke(ORANGE) for c in seuls], lag_ratio=0.2), run_time=1.4)
        self.wait(0.4)

        self.next_section("On compte 20 cases bleues et 3 cases orange.")
        compte = MathTex("P(B)", "=", r"\frac{4\times 5+3\times 1}{49}", "=", r"{23", r"\over", "49}").scale(0.9).next_to(titre, DOWN, buff=0.5, aligned_edge=LEFT)
        self.play(Write(compte[:3]), run_time=1.5)
        self.play(Indicate(doubles, scale_factor=1.03, color=BLUE), Indicate(seuls, scale_factor=1.08, color=ORANGE))
        self.play(FadeIn(compte[3:], shift=0.3 * RIGHT))
        self.wait(0.6)

        self.next_section("Le second tir est arrêté : seules ces 23 cases restent possibles.")
        reste = VGroup(*[c for c in cases if c not in doubles and c not in seuls])
        self.play(FadeOut(reste, scale=0.7), FadeOut(accolade, nom_a))
        self.play(seuls.animate(path_arc=-0.8).arrange(DOWN, buff=0.09).next_to(doubles, RIGHT, buff=0.5), run_time=1.4)
        cadre = SurroundingRectangle(doubles, color=BLUE, buff=0.14, corner_radius=0.12)
        self.play(Create(cadre))
        self.wait(0.4)

        self.next_section("Parmi ces 23 cases, 20 sont des doubles arrêts.")
        reponse = MathTex("P_B(A)", "=", r"{20", r"\over", "23}", font_size=54).next_to(compte, DOWN, buff=0.5, aligned_edge=LEFT)
        reponse[2].set_color(BLUE)
        self.play(Write(reponse[:2]))
        # Le 23 du numérateur descend au dénominateur : c'est le nouvel univers.
        self.play(TransformFromCopy(compte[4], reponse[4], path_arc=PI / 3), FadeIn(reponse[3]), run_time=1.3)
        self.play(TransformFromCopy(doubles, reponse[2]), run_time=1.3)
        self.play(Circumscribe(reponse[2:], color=ORANGE))
        self.wait()
