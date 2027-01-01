#! description {Le plan des nombres complexes se soulève. Une montagne se dresse au point 1. Trois puits se creusent, et tous trois sont posés sur une même ligne violette.}
class Paysage(ThreeDScene):
    def construct(self):
        z = 0.64 if HAUT else 1.0
        A, B, C0, C1 = -1.0, 2.0, -4.0, 28.0    # partie réelle, puis partie imaginaire
        u, v, w = 1.55, 0.345, 0.82

        def sol(a, b, h=0.0):
            return p(u * (a - 0.5), v * (b - 12.0), h)

        def haut(a, b):
            """ln|zeta|, arrondi doucement tout en haut et tout en bas."""
            s = complex(a, b)
            if abs(s - 1) < 0.02:
                s = complex(1.02, 0)
            return 2.7 * np.tanh(np.log(abs(zeta(s)) + 0.0001) / 2.7)

        def relief(a, b):
            return sol(a, b, w * haut(a, b))
        R = (36, 200)
        plat = Surface(lambda a, b: sol(a, b), u_range=[A, B], v_range=[C0, C1], lisse=True, resolution=R, fill_color="#2B4C9B", fill_opacity=1, stroke_opacity=0, contour=0)
        mont = Surface(relief, u_range=[A, B], v_range=[C0, C1], lisse=True, resolution=R, fill_opacity=1, stroke_opacity=0, contour=0)
        mont.set_fill_by_value(axes=ThreeDAxes(x_range=[-5, 5], y_range=[-5, 5], z_range=[-4, 4], x_length=10, y_length=10, z_length=8), colorscale=[(CORAIL, -1.7), ("#4A3F8F", -0.9), ("#2B4C9B", -0.2), (CIEL, 0.75), (IVOIRE, 1.9)], axis=2)

        def mur(a, couleur, e, t0=C0, t1=C1, n=260, d=0.03):
            return fil([relief(a, t0 + (t1 - t0) * i / n) + p(0, 0, d) for i in range(n + 1)], couleur, e)

        def droite(a, couleur, e):
            return fil([sol(a, C0, 0.02), sol(a, C1, 0.02)], couleur, e)
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=0.56 * z, focal_distance=60, frame_center=p(0, -0.35, 0))

        demi = Polygon(sol(1, C0, 0.02), sol(B, C0, 0.02), sol(B, C1, 0.02), sol(1, C1, 0.02), fill_color=CIEL, fill_opacity=0.75, stroke_opacity=0)
        marques = VGroup(*[MathTex(str(a), font_size=52, color=IVOIRE).move_to(sol(a, C0 - 1.5)) for a in (0, 1)])
        axes_ = VGroup(droite(0, GRIS, 2.4), fil([sol(A, 0, 0.02), sol(B, 0, 0.02)], GRIS, 2.4))

        self.next_section("Riemann donne à $s$ des valeurs \\textbf{complexes}. Chaque point de ce plan est un nombre $s$.")
        self.add_sound("corde 2")
        self.play(FadeIn(plat), FadeIn(axes_), FadeIn(marques), run_time=0.9)
        self.wait(3.4)

        self.next_section("La somme infinie n’a un sens qu’à droite de $1$. Une seule fonction la prolonge partout ailleurs.")
        self.add_sound("goutte 4")
        self.play(FadeIn(demi), run_time=0.7)
        self.wait(2.0)
        reste = Polygon(sol(A, C0, 0.02), sol(1, C0, 0.02), sol(1, C1, 0.02), sol(A, C1, 0.02), fill_color=CIEL, fill_opacity=0.45, stroke_opacity=0)
        self.add_sound("glisse 5 2 2")
        self.play(FadeIn(reste), run_time=1.2)
        self.wait(1.8)

        self.next_section("Soulevons le plan. Plus le sol descend, plus $\\zeta(s)$ est proche de $0$.")
        self.play(FadeOut(demi), FadeOut(reste), FadeOut(marques), FadeOut(axes_), run_time=0.4)
        self.add_sound("souffle 4")
        self.move_camera(phi=47 * D, theta=-13 * D, zoom=0.98 * z, frame_center=p(0, 0.1, -0.1), added_anims=[Transform(plat, mont)], run_time=3.2, rate_func=DOUX)
        self.wait(1.8)

        self.next_section(r"En $s=1$, une montagne sans fin : $1+\dfrac12+\dfrac13+\cdots$ devient infinie.")
        self.add_sound("grave")
        cime = fil([sol(1, 0, w * 2.5), sol(1, 0, w * 2.5 + 1.1)], IVOIRE, FORT)
        self.play(Create(cime), run_time=0.9)
        self.wait(2.8)

        self.next_section(r"\definition{Un \textbf{zéro} de zêta est un point où $\zeta(s)=0$. Ici, le fond d’un puits.}")
        self.play(FadeOut(cime), run_time=0.3)
        for i, t in enumerate(ZEROS[:3]):
            bille = Dot3D(sol(0.5, t, 1.5), radius=0.12, color=CORAIL)
            self.play(FadeIn(bille), run_time=0.2)
            self.add_sound(f"goutte {2 + 2 * i}")
            self.play(bille.animate.move_to(sol(0.5, t, (-0.62, -0.5, -0.28)[i])), run_time=0.5, rate_func=rate_functions.ease_in_quad)
        self.wait(2.2)

        self.next_section(r"\definition{La \textbf{bande critique} va de la partie réelle $0$ à la partie réelle $1$.}")
        self.add_sound("accord 3")
        self.play(Create(mur(0.0, IVOIRE, 4)), Create(mur(1.0, IVOIRE, 4, 0.35)), run_time=1.3)
        self.wait(3.0)

        self.next_section("Ces trois puits semblent alignés, au milieu exact de la bande.")
        self.add_sound("glisse 2 7 2")
        self.play(Create(mur(0.5, VIOLET, 7, d=0.05)), run_time=2.0)
        self.wait(2.2)
