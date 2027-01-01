#! description {Un couloir d'hôtel s'enfonce à l'infini. Chaque chambre a son client. Tous avancent d'une chambre et la première se libère. Puis le client de la chambre n va en 2n, et une infinité de places s'ouvrent.}
class Hotel(ThreeDScene):
    def construct(self):
        e, N = 1.35, 26

        def porte(i):
            x = e * i
            c = carreau([p(x - 0.42, 0, 0), p(x + 0.42, 0, 0), p(x + 0.42, 0, 1.55), p(x - 0.42, 0, 1.55)], "#4A3F8F").couche("grille")
            return VGroup(c, fil([p(x - 0.42, 0, 0), p(x - 0.42, 0, 1.55), p(x + 0.42, 0, 1.55), p(x + 0.42, 0, 0)], IVOIRE, 3, 0.8).couche("aire"))

        def client(x, y, couleur):
            """Une silhouette simple : un cône et une tête."""
            corps = nappe(lambda s, u: p(x + (0.27 - 0.19 * u) * np.cos(s), y + (0.27 - 0.19 * u) * np.sin(s), 0.72 * u), [0, TAU], [0, 1], couleur, 1.0, (18, 3))
            return VGroup(corps, Sphere(center=p(x, y, 0.86), radius=0.19, lisse=True, resolution=(9, 14), fill_color=couleur, stroke_opacity=0, contour=0))
        L = e * N
        mur = carreau([p(-1.2, 0.02, -0.0), p(L, 0.02, 0), p(L, 0.02, 2.3), p(-1.2, 0.02, 2.3)], "#1C2B62").couche("fond")
        sol = carreau([p(-1.2, -2.6, 0), p(L, -2.6, 0), p(L, 0.02, 0), p(-1.2, 0.02, 0)], "#2B3F86").couche("fond")
        portes = VGroup(*[porte(i) for i in range(N)])
        num = VGroup(*[lettre(str(i), 38, OR, p(e * i, 0, 1.92)) for i in range(9)])
        y = -0.55
        C = [client(e * i, y, OR) for i in range(N)]
        z = 1.25 * TOUT
        self.set_camera_orientation(phi=74 * D, theta=-90 * D, zoom=z, focal_distance=14, frame_center=p(3.4, 0, 0.7))
        self.next_section("Voici un hôtel qui a une infinité de chambres. Toutes sont occupées.")
        self.play(FadeIn(VGroup(sol, mur, portes, num, *C)), run_time=0.8)
        self.add_sound("glisse 2 5 4")
        self.move_camera(theta=-138 * D, phi=72 * D, frame_center=p(3.0, -0.3, 0.6), run_time=3.6, rate_func=DOUX)
        self.wait(0.6)

        self.next_section("Un voyageur arrive. Chacun passe dans la chambre suivante, et la chambre $0$ se libère.")
        v = client(-1.6, -2.0, CORAIL)
        self.play(FadeIn(v), run_time=0.5)
        self.add_sound("glisse 3 5 2")
        self.play(*[c.animate.shift(p(e, 0, 0)) for c in C], run_time=1.6, rate_func=DOUX)
        self.add_sound("cloche 4")
        self.play(v.animate.shift(p(1.6, y + 2.0, 0)), run_time=1.1, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\application{Un bus infini arrive. Le client de la chambre $n$ va dans la chambre $2n$.}")
        T = [v] + C[:-1]
        self.add_sound("glisse 2 7 3")
        self.play(*[T[i].animate.shift(p(e * i, 0, 0)) for i in range(1, N // 2 + 1)], *[FadeOut(T[i]) for i in range(N // 2 + 1, len(T))], FadeOut(C[-1]), run_time=2.4, rate_func=DOUX)
        self.wait(1.6)

        self.next_section("Toutes les chambres impaires sont libres : tout le bus peut entrer.")
        B = [client(e * (2 * i + 1), -2.6, CIEL) for i in range(N // 2)]
        self.play(FadeIn(VGroup(*B)), run_time=0.5)
        for i in range(4):
            self.add_sound(f"goutte {2 + i}")
        self.play(*[c.animate.shift(p(0, 2.6 + y, 0)) for c in B], run_time=1.5, rate_func=DOUX)
        self.wait(1.8)

        self.next_section(r"\propriete{Un ensemble infini peut avoir la même taille qu’une de ses \textbf{parties}.}")
        self.add_sound("accord 4")
        self.move_camera(theta=-112 * D, phi=66 * D, zoom=1.0 * TOUT, frame_center=p(4.2, -0.3, 0.6), run_time=4.4, rate_func=DOUX)

        self.next_section(r"\attention{Avec un nombre \textbf{fini} de chambres, un hôtel plein reste plein.}")
        self.clear()
        self.set_camera_orientation(phi=74 * D, theta=-90 * D, zoom=1.35 * TOUT, frame_center=p(2 * e, 0, 0.85))
        P = VGroup(*[porte(i) for i in range(5)])
        Q = [client(e * i, y, OR) for i in range(5)]
        self.add(carreau([p(-0.9, 0.02, 0), p(4 * e + 0.9, 0.02, 0), p(4 * e + 0.9, 0.02, 2.0), p(-0.9, 0.02, 2.0)], "#1C2B62").couche("fond"), P, *Q)
        self.add_sound("grave")
        self.play(*[c.animate.shift(p(e, 0, 0)) for c in Q], run_time=1.3, rate_func=DOUX)
        self.wait(2.6)
