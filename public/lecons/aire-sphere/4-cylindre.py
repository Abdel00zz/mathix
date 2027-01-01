#! description {Les bandes de la sphère glissent une à une sur le cylindre qui l'entoure, puis le cylindre se déroule en un rectangle de longueur deux pi r et de largeur deux r.}
class Cylindre(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=72 * DEGREES, theta=-64 * DEGREES, zoom=1.3 * TOUT)
        R = 1.55
        N = 12
        bleus = ["#3E9BD6", "#6CC3F0"]
        ors = [OR, "#E9B04A"]
        b = bandes(R, N, bleus, contour=1.6, rangs=4)

        self.next_section("Entourons la sphère d’un cylindre : même rayon $r$, même hauteur $2r$.")
        self.add(b)

        def paroi(debut, plan):
            return Surface(lambda u, v: np.array([(R + 0.02) * np.cos(u), (R + 0.02) * np.sin(u), v]), u_range=[debut, debut + PI], v_range=[-R, R], lisse=True, resolution=(48, 2), fill_color=OR, fill_opacity=0.14, contour=0).set_z_index(plan)
        cotes = -77 * DEGREES + PI / 2
        cercles = [Circle(radius=R + 0.02, color=OR, stroke_width=4).shift(y * OUT) for y in (-R, R)]
        verre = VGroup(paroi(cotes, -1), *cercles, paroi(cotes - PI, 1))
        self.wait(0.5)
        self.add_sound("corde 4")
        self.play(FadeIn(verre), run_time=0.9)
        self.move_camera(phi=78 * DEGREES, theta=-90 * DEGREES, run_time=2.6, rate_func=DOUX)

        self.next_section(r"Chaque bande glisse jusqu’au cylindre et garde son aire : $2\pi r\times h$.")
        c = VGroup(*[tube(R, -R + 2 * R * i / N, -R + 2 * R * (i + 1) / N, ors[i % 2], contour=1.6, rangs=4) for i in range(N)])
        self.play(FadeOut(verre), run_time=0.4)
        self.add_sound("glisse 1 7 3.6")
        self.play(LaggedStart(*[Transform(b[i], c[i]) for i in range(N)], lag_ratio=0.35), run_time=4.0)
        self.wait(1.0)

        self.next_section("La sphère a donc la même aire que ce cylindre. Déroulons-le.")
        t = ValueTracker(0)
        self.remove(b)
        d = always_redraw(lambda: VGroup(*[deroule(R, -R + 2 * R * i / N, -R + 2 * R * (i + 1) / N, t.get_value(), ors[i % 2], verso="#B98A33") for i in range(N)]))
        self.add(d)
        self.move_camera(zoom=TOUT, run_time=0.8, rate_func=DOUX)
        self.add_sound("glisse 2 6 3")
        self.play(t.animate.set_value(1), run_time=3.0, rate_func=DOUX)
        self.move_camera(phi=90 * DEGREES, run_time=0.7, rate_func=DOUX)

        self.next_section(r"Un rectangle : longueur $2\pi r$, largeur $2r$.")
        L = PI * R
        fl = {"stroke_width": 5, "buff": 0, "tip_length": 0.22}
        bas = DoubleArrow(dans(-L, -R, -R - 0.34), dans(L, -R, -R - 0.34), color=IVOIRE, **fl)
        cote = DoubleArrow(dans(L + 0.26, -R, -R), dans(L + 0.26, -R, R), color=IVOIRE, **fl)
        n = [lettre(r"2\pi r", 62, IVOIRE, dans(0, -R, -R - 0.82)), lettre("2r", 62, IVOIRE, dans(L + 0.70, -R, 0))]
        self.add_sound("cloche 3")
        self.play(GrowFromCenter(bas), FadeIn(n[0]), run_time=0.8)
        self.add_sound("cloche 5")
        self.play(GrowFromCenter(cote), FadeIn(n[1]), run_time=0.8)
        self.wait(2.0)

        self.next_section(r"\propriete{Aire d’une sphère de rayon $r$ : $2\pi r\times 2r=$ \textbf{$4\pi r^2$}.}")
        self.add_sound("accord 4")
        s = bandes(R, N, bleus, contour=1.6, rangs=4)
        self.wait(3.2)
        self.play(FadeOut(bas, cote, *n), run_time=0.4)
        self.play(t.animate.set_value(0), run_time=1.6, rate_func=DOUX)
        self.remove(d)
        k = VGroup(*[tube(R, -R + 2 * R * i / N, -R + 2 * R * (i + 1) / N, ors[i % 2], contour=1.6, rangs=4) for i in range(N)])
        self.add(k)
        self.play(*[Transform(k[i], s[i]) for i in range(N)], run_time=1.4, rate_func=DOUX)
        self.move_camera(phi=72 * DEGREES, theta=-64 * DEGREES, zoom=1.3 * TOUT, run_time=1.4, rate_func=DOUX)
