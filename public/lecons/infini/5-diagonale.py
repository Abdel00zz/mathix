#! description {Un mur de cases claires et sombres : chaque ligne est une suite de 0 et de 1. La diagonale se soulève, chaque case se retourne, et l'on obtient une ligne qui n'était pas dans la liste.}
class Diagonale(ThreeDScene):
    def construct(self):
        M = ["0110100110", "1010011010", "1101100101", "0011010011", "1000110100", "0101011110", "1110001001", "0100111011"]
        c = 0.62 * TOUT
        o = p(-3.1, 2.55) * TOUT

        def ici(i, j, z=0.0):
            return o + p(j * c, -i * c, z)

        def case(v, clair=1.0, e=2.5):
            a = 0.46 * c
            return plein([p(-a, -a), p(a, -a), p(a, a), p(-a, a)], OR if v == "1" else "#2A3C80", clair, IVOIRE, e)
        mur = {(i, j): case(M[i][j]).shift(ici(i, j)) for i in range(8) for j in range(10)}
        suite = VGroup(*[case(M[i][(j * 3 + i) % 10], 0.5 - 0.14 * (j - 10), 0).shift(ici(i, j)) for i in range(8) for j in range(10, 13)])
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=1)
        self.next_section("Chaque ligne est une suite infinie de $0$ et de $1$. Supposons la liste complète.")
        for i in range(8):
            if i % 2 == 0:
                self.add_sound(f"goutte {2 + i // 2}")
            self.play(FadeIn(VGroup(*[mur[(i, j)] for j in range(10)])), run_time=0.24)
        self.play(FadeIn(suite), run_time=0.5)
        self.wait(2.2)

        self.next_section("Soulevons la diagonale, puis changeons chacun de ses chiffres.")
        self.play(*[mur[q].animate.set_opacity(0.38) for q in mur if q[0] != q[1]], run_time=0.6)
        self.move_camera(phi=52 * D, theta=-64 * D, zoom=1.05, run_time=1.4, rate_func=DOUX)
        d = VGroup(*[case(M[i][i]).shift(ici(i, i)) for i in range(8)])
        self.add(d)
        self.play(*[mur[(i, i)].animate.set_opacity(0.12) for i in range(8)], run_time=0.3)
        self.add_sound("glisse 3 6 2")
        self.play(d.animate.shift(p(0, 0, 1.0)), run_time=1.0, rate_func=DOUX)
        N = []
        for i in range(8):
            a, q = d[i], ici(i, i, 1.0)
            b = case("0" if M[i][i] == "1" else "1").shift(q).rotate(-PI / 2, axis=UP, about_point=q)
            self.add_sound(f"goutte {2 + i % 5}")
            self.play(Rotate(a, PI / 2, axis=UP, about_point=q), run_time=0.13, rate_func=linear)
            self.remove(a)
            self.add(b)
            self.play(Rotate(b, PI / 2, axis=UP, about_point=q), run_time=0.13, rate_func=linear)
            N.append(b)
        self.wait(0.3)

        self.next_section("Posons la nouvelle suite sous la liste.")
        self.move_camera(phi=0, theta=-90 * D, zoom=1, added_anims=[N[i].animate.shift(ici(8.5, i) - ici(i, i, 1.0)) for i in range(8)], run_time=2.0, rate_func=DOUX)
        self.play(*[mur[q].animate.set_opacity(1.0) for q in mur], run_time=0.5)
        self.wait(1.2)

        self.next_section("Elle diffère de la première au rang $1$, de la deuxième au rang $2$, et ainsi de suite.")
        for i in range(8):
            r = VGroup(*[Square(0.98 * c, color=CORAIL, stroke_width=8, fill_opacity=0).move_to(ici(y, i)) for y in (i, 8.5)])
            self.add_sound(f"cloche {2 + i % 5}")
            self.play(FadeIn(r), run_time=0.2)
            self.wait(0.24)
            self.play(FadeOut(r), run_time=0.14)
        self.wait(0.4)

        self.next_section(r"\propriete{Aucune liste ne les contient toutes : ces suites ne sont \textbf{pas dénombrables}.}")
        self.add_sound("accord 4")
        self.wait(4.2)

        self.next_section("Un nombre réel s’écrit avec une infinité de chiffres : $\\mathbb{R}$ est donc plus grand que $\\mathbb{N}$.")
        self.wait(4.6)

        self.next_section(r"\attention{Ajouter la suite oubliée ne suffit pas : la nouvelle liste a sa propre \textbf{diagonale}.}")
        self.add_sound("grave")
        self.play(*[n.animate.shift(p(0, 0.5 * c)) for n in N], run_time=0.8, rate_func=DOUX)
        self.wait(3.4)
