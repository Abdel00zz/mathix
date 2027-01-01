#! description {Au soleil de midi, un puits est éclairé jusqu'au fond, mais un bâton planté plus loin a une petite ombre. La caméra recule jusqu'à voir toute la Terre. Le même petit angle se retrouve au centre, et il entre cinquante fois dans un tour.}
class Terre(MovingCameraScene):
    def construct(self):
        R, O, a = 2.75 * TOUT, p(0, -0.25), 97.2
        h = 0.3 * TOUT
        S, A = polaire(R, 90, O), polaire(R, a, O)
        bout = polaire(R + h, a, O)
        # le pied du rayon qui frôle le bout du bâton
        q = p(bout[0], O[1] + np.sqrt(R * R - (bout[0] - O[0]) ** 2))
        cadre = self.camera.frame
        L, H = config.frame_width, config.frame_height
        terre = Circle(radius=R, color=IVOIRE, stroke_width=4, fill_color=[SOL, CIEL], fill_opacity=1, sheen_direction=UP).move_to(O)
        puits = plein([S + p(-0.022, 0.004), S + p(0.022, 0.004), S + p(0.022, -0.2), S + p(-0.022, -0.2)], NUIT)
        eau = plein([S + p(-0.015, 0.006), S + p(0.015, 0.006), S + p(0.015, -0.2), S + p(-0.015, -0.2)], OR)
        baton = Line(A, bout, color=CORAIL, stroke_width=9)
        rayons = VGroup(*[Line(p(x, 3.6), p(x, O[1] + np.sqrt(max(R * R - x * x, 0))), color=OR, stroke_width=2.5, stroke_opacity=0.45) for x in [-2.4 * TOUT + 0.4 * TOUT * i for i in range(13)] if abs(x) > 0.05])
        r1 = Line(p(0, 3.6), S, color=OR, stroke_width=4)
        r2 = Line(p(bout[0], 3.6), q, color=OR, stroke_width=4)
        z = 0.13
        cadre.scale(z).move_to(S + p(-0.17, 0.13) * TOUT)
        self.add(terre, puits)
        self.next_section("Il est midi. À Syène, en $S$, le soleil éclaire le fond d’un puits.")
        ls = lettre("S", 40 * z, IVOIRE, S + p(0.07, -0.05))
        self.play(FadeIn(ls), run_time=0.5)
        self.add_sound("glisse 6 3 2")
        self.play(Create(r1), run_time=1.1)
        self.play(FadeIn(eau), run_time=0.6)
        self.wait(2.0)

        self.next_section("Au même instant, à Alexandrie, en $A$, un bâton a une petite ombre.")
        la = lettre("A", 40 * z, IVOIRE, A + p(-0.02, -0.07))
        self.play(FadeIn(baton), FadeIn(la), run_time=0.5)
        self.add_sound("glisse 5 2 2")
        self.play(Create(r2), run_time=1.1)
        ombre = fil([A, q], NUIT, 9)
        angle = secteur(bout, 0.24 * TOUT, a + 180, 270, CORAIL)
        self.play(FadeIn(ombre), FadeIn(angle), run_time=0.7)
        self.wait(2.0)

        self.next_section("Reculons. Prolongeons le puits et le bâton jusqu’au centre de la Terre.")
        self.play(cadre.animate.scale(1 / z).move_to(ORIGIN), FadeOut(ls), FadeOut(la), run_time=2.6, rate_func=DOUX)
        self.play(FadeIn(rayons), Create(Line(S, O, color=IVOIRE, stroke_width=4)), Create(Line(A, O, color=IVOIRE, stroke_width=4)), run_time=1.0)
        self.add(DashedLine(q, p(bout[0], O[1]), color=OR, stroke_width=4, dash_length=0.12))
        haut = secteur(bout, R, a + 180, 270, CORAIL, 0.8)
        self.add_sound("cloche 4")
        self.play(FadeIn(haut), run_time=0.7)
        self.wait(1.2)

        self.next_section(r"\propriete{Rayons parallèles, angles \textbf{égaux} : ce sont deux angles alternes-internes.}")
        self.play(cadre.animate.scale(0.62).move_to(p(0, 1.2) * TOUT), run_time=1.2, rate_func=DOUX)
        self.add_sound("glisse 3 6 2")
        coin = secteur(bout, R, a + 180, 270, CORAIL, 0.8)
        self.play(Rotate(coin, PI, about_point=(bout + O) / 2), run_time=1.9, rate_func=DOUX)
        self.wait(1.6)
        self.play(cadre.animate.scale(1 / 0.62).move_to(ORIGIN), FadeOut(haut), run_time=1.0, rate_func=DOUX)

        self.next_section("Cet angle mesure $7{,}2^\\circ$. Il entre $50$ fois dans un tour complet.")
        n = ValueTracker(1.0)
        self.play(FadeOut(coin), run_time=0.2)

        def parts():
            m = int(n.get_value() + 1e-6)
            return VGroup(*[secteur(O, R, 90 + 7.2 * i, 97.2 + 7.2 * i, CORAIL if i % 2 == 0 else OR, 0.92) for i in range(0, m)])
        self.add(always_redraw(parts))
        self.add_sound("glisse 2 7 4")
        self.play(n.animate.set_value(50), run_time=3.4, rate_func=DOUX)
        self.wait(1.2)

        self.next_section(r"\application{Il y a environ $800$ km d’Alexandrie à Syène. Calculons le tour de la Terre.}")
        self.wait(3.8)
        self.next_section(r"\ligne[On a]{360\div 7{,}2=50}{Un tour contient cinquante de ces angles.}")
        self.add_sound("goutte 2")
        self.wait(2.8)
        self.next_section(r"\ligne[Alors]{L=50\times 800\text{ km}}{Le tour contient cinquante fois la même distance.}")
        self.add_sound("goutte 3")
        self.wait(2.6)
        self.next_section(r"\resultat[Donc]{le tour de la Terre mesure environ $40\,000$ km}{}")
        self.add_sound("accord 5")
        self.wait(2.4)
