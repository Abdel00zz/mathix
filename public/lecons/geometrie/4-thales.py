#! description {Une pyramide et un bâton sont éclairés par le même soleil. La caméra passe de l'espace au profil : on voit deux triangles de même forme. Le rapport du petit donne la hauteur de la pyramide.}
class Thales(ThreeDScene):
    def construct(self):
        # Une unité pour soixante mètres : demi-base 115 m, hauteur 146 m, ombre 219 m comptée depuis le centre.
        w, h, l = 115 / 60, 146 / 60, 219 / 60
        x0, hb, lb = 4.35, 0.9, 1.35  # le bâton, dessiné bien plus grand que nature
        S, base = p(0, 0, h), [p(w, -w), p(w, w), p(-w, w), p(-w, -w)]
        c = p(1.95, 0, 1.0)
        z = 0.92 * TOUT
        sol = nappe(lambda u, v: p(1.6 + 5.3 * u * np.cos(v), 5.3 * u * np.sin(v), -0.03), [0, 1], [0, TAU], SOL, 1.0, (2, 72)).couche("fond")
        ombre = VGroup(carreau([p(0, -w, 0.004), p(l, 0, 0.004), p(0, w, 0.004)], "#101D45"), fil([p(x0, 0, 0.02), p(x0 + lb, 0, 0.02)], "#101D45", 9)).couche("grille")

        def pyramide(clair=1.0):
            return VGroup(*[carreau([base[i], base[(i + 1) % 4], S], OR, clair) for i in range(4)], *[Line(q, S, color=IVOIRE, stroke_width=3) for q in base], *[Line(base[i], base[(i + 1) % 4], color=IVOIRE, stroke_width=3) for i in range(4)])
        baton = Line(p(x0, 0), p(x0, 0, hb), color=CORAIL, stroke_width=10)
        d = p(l, 0, -h) / np.linalg.norm(p(l, 0, -h))

        def rayon(q, a=2.4):
            return Line(q - a * d, q, color=OR, stroke_width=3.5)
        self.set_camera_orientation(phi=66 * D, theta=-38 * D, zoom=z, frame_center=c)
        self.next_section("Selon la légende, Thalès mesura une pyramide avec un simple bâton.")
        g = pyramide()
        self.play(FadeIn(sol), FadeIn(g), FadeIn(baton), run_time=0.8)
        self.move_camera(theta=-62 * D, run_time=3.6, rate_func=DOUX)

        self.next_section("Le soleil dessine deux ombres. Ses rayons arrivent tous parallèles.")
        r = VGroup(*[rayon(p(x, 0), 6.2) for x in (l, x0 + lb)])
        self.add_sound("glisse 5 2 3")
        self.play(FadeIn(ombre), Create(r), run_time=1.6)
        self.wait(2.6)

        self.next_section("Plaçons-nous de profil. Deux triangles de même forme apparaissent.")
        T = VGroup(plein([p(0, 0), p(l, 0), S], CIEL, 0.7, IVOIRE, 5), plein([p(x0, 0), p(x0 + lb, 0), p(x0, 0, hb)], CORAIL, 0.85, IVOIRE, 5))
        self.move_camera(phi=90 * D, theta=-90 * D, zoom=1.12 * TOUT, focal_distance=200, run_time=2.4, rate_func=DOUX)
        self.remove(g, sol, ombre, r)
        self.add(pyramide(0.22), Line(p(-w - 0.2, 0), p(x0 + lb + 0.2, 0), color=IVOIRE, stroke_width=3), *[rayon(p(x, 0), 4.9) for x in (l, x0 + lb)])
        self.add_sound("cloche 4")
        self.play(FadeIn(T), run_time=0.8)
        self.wait(1.4)

        self.next_section(r"\propriete{Théorème de Thalès : les côtés étant parallèles, les longueurs sont \textbf{proportionnelles}.}")
        s = ValueTracker(0.0)

        def glisse():
            t = s.get_value()
            o, a, b = p(x0 * (1 - t), 0), lb + t * (l - lb), hb + t * (h - hb)
            return plein([o, o + p(a, 0), o + p(0, 0, b)], CORAIL, 0.6, IVOIRE, 5)
        self.add(always_redraw(glisse))
        self.add_sound("glisse 2 6 2")
        self.play(s.animate.set_value(1), run_time=2.2, rate_func=DOUX)
        self.wait(2.4)

        self.next_section(r"\application{Le bâton de $2$ m a une ombre de $3$ m. Celle de la pyramide mesure $219$ m.}")
        self.play(s.animate.set_value(0), run_time=0.8, rate_func=DOUX)
        self.play(FadeIn(VGroup(lettre("219", 46, IVOIRE, p(l / 2 + 0.2, 0, -0.36)), lettre("h", 50, IVOIRE, p(-0.26, 0, 1.0)), lettre("3", 46, IVOIRE, p(x0 + lb / 2, 0, -0.36)), lettre("2", 46, IVOIRE, p(x0 - 0.22, 0, 0.45)))), run_time=0.6)
        self.wait(2.8)
        self.next_section(r"\ligne[On a]{\dfrac{h}{219}=\dfrac{2}{3}}{Le même rapport dans les deux triangles.}")
        self.add_sound("goutte 2")
        self.wait(3.0)
        self.next_section(r"\ligne{\iff h=219\times\dfrac{2}{3}}{On multiplie par la longueur de l’ombre.}")
        self.add_sound("goutte 3")
        self.wait(2.8)
        self.next_section(r"\resultat[Donc]{la pyramide mesure $146$ m}{}")
        self.add_sound("accord 5")
        self.wait(2.4)
