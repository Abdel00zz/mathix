#! description {Une feuille pliée en deux quatre fois devient un bloc de seize couches. Puis une pile part de la Terre : à 41 plis elle dépasse la moitié du chemin, à 42 plis elle dépasse la Lune.}
COUCHE = 0.05


def bloc(x0, x1, y0, y1, z0, z1, n, tr):
    """Une pile de n couches. tr place chaque point dans l'espace."""
    S = [[tr(p(x, y, z)) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))] for z in (z0, z1)]
    g = VGroup(facette(S[0], RECTO, RECTO), facette(S[1], RECTO, RECTO))
    for i in range(4):
        j = (i + 1) % 4
        g.add(facette([S[0][i], S[0][j], S[1][j], S[1][i]], VERSO, VERSO))
        for k in range(1, n):
            a = S[0][i] + (S[1][i] - S[0][i]) * k / n
            b = S[0][j] + (S[1][j] - S[0][j]) * k / n
            g.add(Line(a, b, color="#3B82B8", stroke_width=2.2))
    return g


class Epaisseur(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=62 * DEGREES, theta=-62 * DEGREES, zoom=1.02 * TOUT)
        a = ValueTracker(0.0)
        e = [6.0, 4.4, 1]  # longueur, largeur, nombre de couches

        def pile(L, l, n, sens):
            h = n * COUCHE
            A, B = (p(0, -1, h), p(0, 1, h)) if sens == 0 else (p(1, 0, h), p(-1, 0, h))

            def f():
                t = a.get_value()
                q = t / PI
                # la pile reste au milieu de l'image pendant qu'elle diminue
                d = p(-L / 4 * q, 0) if sens == 0 else p(0, -l / 4 * q)

                def reste(m):
                    return m + d

                def leve(m):
                    return tourne(m, A, B, t) + d
                if sens == 0:
                    return VGroup(bloc(0, L / 2, -l / 2, l / 2, 0, h, n, reste), bloc(-L / 2, 0, -l / 2, l / 2, 0, h, n, leve))
                return VGroup(bloc(-L / 2, L / 2, 0, l / 2, 0, h, n, reste), bloc(-L / 2, L / 2, -l / 2, 0, 0, h, n, leve))
            return f

        def plie(L, l, n, sens, duree, z, avant=0.0):
            a.set_value(0.0)
            g = always_redraw(pile(L, l, n, sens))
            self.add(g)
            if avant:
                self.wait(avant)
            self.move_camera(zoom=z * TOUT, added_anims=[a.animate.set_value(PI)], run_time=duree, rate_func=DOUX)
            self.remove(g)
        self.next_section(r"Une feuille a une épaisseur de $0{,}1$ mm. Un pli en deux donne deux couches.")
        self.add_sound("glisse 2 4 2")
        plie(6.0, 4.4, 1, 0, 2.2, 1.1, 1.0)
        a.set_value(0.0)
        s = always_redraw(pile(3.0, 4.4, 2, 1))
        self.add(s)
        self.wait(1.0)

        self.next_section("Chaque pli double le nombre de couches : quatre, puis huit, puis seize.")
        self.remove(s)
        self.add_sound("glisse 2 4 2")
        plie(3.0, 4.4, 2, 1, 1.4, 1.35)
        self.add_sound("glisse 3 5 2")
        plie(3.0, 2.2, 4, 0, 1.4, 1.75)
        self.add_sound("glisse 4 6 2")
        plie(1.5, 2.2, 8, 1, 1.4, 2.1)
        b = bloc(-0.75, 0.75, -0.55, 0.55, 0, 16 * COUCHE, 16, lambda q: q)
        self.add(b)
        self.move_camera(zoom=2.3 * TOUT, run_time=1.0, rate_func=DOUX)

        self.next_section(r"\propriete{Après $n$ plis en deux, la pile compte \textbf{$2^n$} couches.}")
        self.add_sound("accord 3")
        self.move_camera(theta=-28 * DEGREES, run_time=2.8, rate_func=DOUX)
        self.wait(1.0)

        self.next_section(r"\application{La Lune est à $384\,000$ km. Combien de plis faut-il pour l’atteindre ?}")
        self.play(FadeOut(b), run_time=0.4)
        self.set_camera_orientation(phi=0, theta=-90 * DEGREES, zoom=1.0)
        k = ou(0.9, 0.58)
        T, N = p(-4.8 * k, 0), p(4.8 * k, 0)
        terre = Sphere(radius=0.5 * ou(1, 0.8), lisse=True, resolution=(48, 24), fill_color=RECTO, stroke_opacity=0, contour=0).move_to(T)
        lune = Sphere(radius=0.2 * ou(1, 0.8), lisse=True, resolution=(48, 24), fill_color="#D9DEE8", stroke_opacity=0, contour=0).move_to(N + p(0, 0.42))
        self.play(FadeIn(terre, lune), run_time=0.7)
        self.wait(2.4)

        c = ValueTracker(38.0)

        def long():
            return 9.6 * k * 2 ** c.get_value() * 1e-4 / 3.84e8
        tour = always_redraw(lambda: Rectangle(width=long(), height=0.2, stroke_width=0, fill_color=[OR, VERSO], fill_opacity=1).move_to(T + p(long() / 2, 0, -0.6)))

        def nombre(n):
            return lettre(str(n), 40, OR, T + p(9.6 * k * 2 ** n * 1e-4 / 3.84e8, -0.42))
        self.next_section(r"\ligne[On a]{2^{41}\times 10^{-4}\ \text{m}\approx 2{,}2\times 10^{8}\ \text{m}}{Après quarante et un plis, la pile dépasse la moitié du chemin.}")
        self.add(tour)
        x = nombre(39)
        self.play(c.animate.set_value(39), run_time=0.6, rate_func=DOUX)
        self.add(x)
        for n in (40, 41):
            self.add_sound(f"cloche {n - 38}")
            self.play(c.animate.set_value(n), FadeOut(x), run_time=0.8, rate_func=DOUX)
            x = nombre(n)
            self.add(x)
            self.wait(0.5)
        self.wait(0.8)

        self.next_section(r"\ligne[et]{2^{42}\times 10^{-4}\ \text{m}\approx 4{,}4\times 10^{8}\ \text{m}}{Un pli de plus, et la pile double.}")
        self.add_sound("accord 5")
        self.play(c.animate.set_value(42), FadeOut(x), run_time=1.2, rate_func=DOUX)
        self.add(nombre(42))
        self.wait(1.2)
        self.next_section(r"\ligne[Or]{la Lune est à $3{,}84\times 10^{8}$ m}{}")
        self.add_sound("goutte 4")
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{il faut $42$ plis}{}")
        self.add_sound("accord 2")
        self.wait(1.8)

        self.next_section(r"\attention{À la main, on dépasse rarement \textbf{sept} plis : le papier devient trop épais.}")
        self.add_sound("grave")
        self.wait(3.8)
