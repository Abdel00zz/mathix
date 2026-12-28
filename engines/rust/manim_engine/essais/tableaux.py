from manim import *


class Tableaux(Scene):
    def construct(self):
        t = Table([["1", "2", "3"], ["4", "5", "6"]], row_labels=[Text("A"), Text("B")], col_labels=[Text("x"), Text("y"), Text("z")], include_outer_lines=True).scale(0.7).to_edge(UP)
        self.play(t.create())
        t.add_highlighted_cell((2, 2), color=GREEN)
        self.play(t.get_rows()[1].animate.set_color(RED), Indicate(t.get_entries((3, 4))))
        m = MathTable([[r"\frac12", "x^2"], [r"\pi", "0"]]).scale(0.6).to_corner(DL)
        d = DecimalTable([[1.5, 2.25], [3.125, 4]], element_to_mobject_config={"num_decimal_places": 2}).scale(0.6).next_to(m, RIGHT, buff=1)
        i = IntegerMatrix([[1, -2], [3, 4]]).next_to(d, RIGHT, buff=1)
        self.play(FadeIn(m, d, i))
        self.play(Write(i.get_brackets()), i.get_entries()[1].animate.set_color(YELLOW))
        b = BarChart(values=[-5, 40, -10, 20, -3], bar_names=["un", "deux", "trois", "quatre", "cinq"], y_range=[-20, 50, 10], y_length=5, x_length=9, x_axis_config={"font_size": 36})
        self.clear()
        self.play(Create(b))
        self.play(FadeIn(b.get_bar_labels(font_size=40)))
        self.play(b.animate.change_bar_values([10, 20, 30, 40, 45]))
        v = VGroup(*[Integer(n) for n in range(5)]).arrange(RIGHT)
        liste = BulletedList("Premier", "Deuxième", "Troisième", height=2, width=4)
        self.clear()
        self.add(v.to_edge(UP), liste)
        self.play(liste.animate.fade_all_but(1))
        c = Title("Un titre souligné")
        self.play(Write(c), FadeOut(v))
        p = Paragraph("Deux lignes", "centrées", alignment="center").to_edge(DOWN)
        self.play(AddTextLetterByLetter(Text("Lettre à lettre").shift(2 * DOWN)), FadeIn(p))
