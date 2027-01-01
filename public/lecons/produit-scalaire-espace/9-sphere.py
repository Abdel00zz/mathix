#! description {Un point tourne à distance constante d'un centre et dessine une sphère. Deux angles suffisent pour le placer : l'un autour de l'axe, l'autre vers le pôle.}
class EquationSphere(Scene):
    def construct(self):
        k = TOUT
        R = 2.0
        S = Espace(p(0, 0.05) * k, 1.45 * k, 24, 20)
        I, J, Z = p(1, 0, 0), p(0, 1, 0), p(0, 0, 1)
        a, b = ValueTracker(0.3), ValueTracker(0.2)

        def sur(th, ph):
            return R * p(np.cos(ph) * np.cos(th), np.cos(ph) * np.sin(th), np.sin(ph))

        def rayon():
            q = sur(a.get_value(), b.get_value())
            s = S.ici(q)
            return VGroup(droite3(S, ORIGIN, q, OR, FORT), nom("R", OR, 0.5 * s + 0.28 * normale(unite(s))), lettre3(S, "M", CORAIL, q, 0.38 * unite(s)))
        centre = VGroup(point(S.ici(ORIGIN), IVOIRE), nom(r"\Omega", IVOIRE, S.ici(ORIGIN) + p(-0.3, -0.22)))
        vif = always_redraw(rayon)
        cb = derriere_boule(S, ORIGIN, R)
        forme = VGroup(boule(S, ORIGIN, R, CORAIL), cercle3(S, ORIGIN, I, J, R, CORAIL, CONSTRUIT, cb, 0.55))
        self.next_section(r"\definition{La \textbf{sphère} de centre $\Omega$ et de rayon $R$ est l’ensemble des points $M$ tels que : $\Omega M=R$.}")
        self.add_sound("goutte 3")
        self.play(FadeIn(centre), FadeIn(vif), run_time=0.6)
        self.add_sound("glisse 2 6 2.4")
        self.play(a.animate.set_value(2.2), b.animate.set_value(0.9), run_time=1.7, rate_func=DOUX)
        self.add_sound("accord 2")
        self.play(FadeIn(forme), run_time=0.7)
        self.bring_to_front(centre, vif)
        self.play(a.animate.set_value(1.85), b.animate.set_value(0.45), run_time=1.5, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\propriete{Avec $\Omega(a\,;b\,;c)$, on élève au carré : $(x-a)^2+(y-b)^2+(z-c)^2=R^2$.}")
        self.add_sound("accord 4")
        self.wait(5.0)

        self.next_section("Deux angles placent $M$ : $\\theta$ tourne autour de l’axe vertical, $\\varphi$ monte vers le pôle.")
        th, ph = ValueTracker(0.02), ValueTracker(0.0)

        def deux():
            t, f = th.get_value(), ph.get_value()
            m, q = sur(t, 0), sur(t, f)
            g = VGroup(droite3(S, ORIGIN, sur(0, 0), GRIS, CONSTRUIT), droite3(S, ORIGIN, m, GRIS, CONSTRUIT))
            if t > 0.1:
                g.add(angle3(S, ORIGIN, I, m, 0.75, VIOLET), nom(r"\theta", VIOLET, S.ici(1.0 * p(np.cos(0.5 * t), np.sin(0.5 * t), 0)) + p(0, -0.06)))
            if f > 0.1:
                g.add(angle3(S, ORIGIN, m, q, 0.95, OR), nom(r"\varphi", OR, S.ici(1.2 * p(np.cos(0.5 * f) * np.cos(t), np.cos(0.5 * f) * np.sin(t), np.sin(0.5 * f)))))
                g.add(ligne3(S, [sur(t, f * i / 24) for i in range(25)], OR, CONSTRUIT))
            g.add(droite3(S, ORIGIN, q, IVOIRE, TRAIT), lettre3(S, "M", CORAIL, q, 0.38 * unite(S.ici(q) - S.ici(ORIGIN))))
            return g
        self.play(FadeOut(vif), run_time=0.3)
        place = always_redraw(deux)
        self.add(place, tirets3(S, ORIGIN, R * Z))
        self.bring_to_front(centre)
        self.add_sound("glisse 2 4 1.4")
        self.play(th.animate.set_value(1.25), run_time=1.5, rate_func=DOUX)
        self.add_sound("glisse 4 6 1.2")
        self.play(ph.animate.set_value(0.8), run_time=1.4, rate_func=DOUX)
        self.wait(2.2)

        self.next_section(r"\propriete{D’où une \textbf{représentation paramétrique} de la sphère : $\begin{cases}x=a+R\cos\varphi\cos\theta\\y=b+R\cos\varphi\sin\theta\\z=c+R\sin\varphi\end{cases}$}")
        self.add_sound("accord 4")
        self.wait(5.4)

        T = Espace(p(0, 0.2) * k, 0.68 * k, 4, 22, CENTRE)
        self.next_section(r"\application{Trouver une équation de la bille : centre $\Omega(2\,;3\,;4)$, rayon $3$.}")
        effacer(self)
        self.add_sound("goutte 3")
        self.play(FadeIn(bille(T)), FadeIn(VGroup(droite3(T, CENTRE, CENTRE + RAYON * unite(p(-0.2, 1, 0.5)), OR, TRAIT), nom("3", OR, T.ici(CENTRE + 0.55 * RAYON * unite(p(-0.2, 1, 0.5))) + p(-0.06, 0.32)), point3(T, CENTRE, IVOIRE), nom(r"\Omega", IVOIRE, T.ici(CENTRE) + p(-0.3, -0.16)))), run_time=0.7)
        self.wait(2.2)
        self.next_section(r"\ligne[On a]{(x-2)^2+(y-3)^2+(z-4)^2=9}{Attention : à droite, c’est le carré du rayon.}")
        self.add_sound("goutte 4")
        self.wait(3.0)
        self.next_section(r"\resultat[Donc]{x^2+y^2+z^2-4x-6y-8z+20=0}{On développe, et on rassemble les nombres.}")
        self.add_sound("accord 3")
        self.wait(3.2)
