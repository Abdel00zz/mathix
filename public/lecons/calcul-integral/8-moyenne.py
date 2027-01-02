#! description {De l'eau remplit la surface sous le profil. Elle oscille, puis se calme : sa surface devient horizontale. Une ligne marque la hauteur moyenne, une autre, un peu plus haute, la moyenne des deux bouts.}
class Moyenne(Scene):
    def construct(self):
        R, f = VASE, profil
        mu = np.e - 1
        fond = feuille(R, (0, 4), (0, 3), (4,), (1,))
        q = ValueTracker(1.0)
        niveau = lambda x: mu + q.get_value() * (f(x) - mu)
        eau = always_redraw(lambda: aire(R, niveau, 0, 4, CIEL, 0.5))
        dessus = always_redraw(lambda: courbe(R, niveau, 0, 4, CIEL, FORT))
        murs = VGroup(segment(en(R, 0), en(R, 0, 2.95), IVOIRE, TRAIT), segment(en(R, 4), en(R, 4, 2.95), IVOIRE, TRAIT))

        self.next_section("Remplissons d’eau la surface sous notre courbe, entre deux parois. Que devient-elle en se calmant ?")
        self.add(eau, fond, dessus)
        self.add_sound("souffle 2")
        self.play(FadeIn(murs), run_time=0.7)
        quoi = mystere(OR, en(R, 1.3, 2.3), 62)
        self.play(FadeIn(quoi), run_time=0.5)
        self.wait(3.0)

        self.next_section("Aucune goutte ne se perd : l’aire reste la même. La hauteur, elle, devient constante.")
        self.play(FadeOut(quoi), run_time=0.3)
        self.add_sound("glisse 5 2 3")
        self.play(UpdateFromAlphaFunc(q, lambda m, t: m.set_value((1 - t) ** 1.8 * np.cos(4 * PI * t))), run_time=3.4, rate_func=linear)
        q.set_value(0)
        self.wait(1.9)

        self.next_section(r"\definition{La \textbf{valeur moyenne} de $f$ sur $[a\,;b]$ est $\mu=\dfrac{1}{b-a}\int_a^b f(x)\,\mathrm dx$.}")
        m = VGroup(segment(en(R, 0, mu), en(R, 4, mu), OR, TRAIT), nom(r"\mu", OR, en(R, 0, mu) + p(-0.3, 0), 40)).couche("texte")
        self.add_sound("accord 4")
        self.play(FadeIn(m), run_time=0.5)
        self.wait(4.2)

        self.next_section("Une fonction continue passe par sa valeur moyenne : il existe $c$ tel que $f(c)=\\mu$.")
        self.add_sound("glisse 2 4 1")
        self.play(q.animate.set_value(1), run_time=1.1, rate_func=LENT)
        k = 4 * np.log(mu)
        C = VGroup(tirets(en(R, k, mu), en(R, k), IVOIRE), point(en(R, k, mu), OR, 0.12), repere_x(R, k, "c"))
        self.add_sound("cloche 8")
        self.play(FadeIn(C), run_time=0.6)
        self.wait(2.7)

        self.next_section(r"\application{Calculons la hauteur moyenne du profil : $f(x)=e^{\frac x4}$ sur $[0\,;4]$.}")
        self.add_sound("goutte 4")
        self.wait(2.7)
        self.next_section(r"\ligne[On a]{\mu=\dfrac14\int_0^4 e^{\frac x4}\,\mathrm dx=\dfrac{4e-4}4}{Cette intégrale est déjà connue.}")
        self.add_sound("goutte 5")
        self.wait(3.0)
        self.next_section(r"\resultat[Donc]{\mu=e-1\approx1{,}72}{}")
        self.add_sound("cloche 11")
        self.wait(2.6)

        self.next_section(r"\attention{La moyenne des deux bouts donne $\dfrac{1+e}2\approx1{,}86$. Ce n’est \textbf{pas} la valeur moyenne.}")
        h = (1 + np.e) / 2
        bouts = VGroup(point(en(R, 0, 1), CORAIL, 0.11), point(en(R, 4, np.e), CORAIL, 0.11))
        faux = tirets(en(R, 0, h), en(R, 4, h), CORAIL, TRAIT)
        self.add_sound("grave")
        self.play(FadeOut(C), FadeIn(bouts), run_time=0.5)
        self.play(FadeIn(faux), run_time=0.5)
        self.wait(3.0)
