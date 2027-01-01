#! description {Observer la fréquence de deux tirages.}
class Frequence(Scene):
    def construct(self):
        self.next_section(r"Trois boules rouges, deux bleues. On tire au hasard deux boules sans remise.")
        a = p(0, -1.7)
        B = contenu(a, 3, 2)
        self.play(FadeIn(urne(a)), FadeIn(B, lag_ratio=0.15), run_time=1.4)
        self.wait(3.4)

        self.next_section(r"Même couleur ou deux couleurs différentes ? Faites votre pari avant de voir la suite.")
        q = VGroup(paire(0, 1, p(-1.5, 1.82), 0.31), paire(1, 3, p(1.5, 1.82), 0.31), nom("?", OR, p(0, 1.82), 52))
        self.play(FadeIn(q), run_time=0.8)
        self.wait(4.2)

        self.next_section(r"Une rouge et une bleue. On marque un succès, puis on remet les deux boules.")
        x, y = B[0].get_center(), B[3].get_center()
        self.play(FadeOut(q), B[3].animate.move_to(p(0.44,1.76)), run_time=0.9)
        self.play(B[0].animate.move_to(p(-0.44,1.76)), run_time=0.9)
        self.wait(1.6)
        self.play(B[0].animate.move_to(x), B[3].animate.move_to(y), run_time=1.1)
        self.wait(0.8)

        self.next_section(r"\definition{La fréquence des succès est leur nombre divisé par le nombre de parties.}")
        self.play(*[FadeOut(o) for o in self.mobjects], run_time=0.6)
        # Deux suites reproductibles. Le numéro restant est choisi parmi les quatre autres.
        def serie(g):
            s, pts = 0, []
            for n in range(1, 1001):
                g = (g * 16807) % 2147483647
                i = int(g * 5 / 2147483647)
                g = (g * 16807) % 2147483647
                j = int(g * 4 / 2147483647)
                if j >= i:
                    j += 1
                if (i < 3) != (j < 3):
                    s += 1
                if n < 100 or n % 5 == 0:
                    pts.append(p(-2.7 + 5.5*np.sqrt(n/1000), -2.12 + 4.24*s/n))
            return pts
        axes = VGroup(segment(p(-2.7,2.4),p(-2.7,-2.12),GRIS,CONSTRUIT), segment(p(-2.7,-2.12),p(3.1,-2.12),GRIS,CONSTRUIT))
        for f, t in [(0,"0"),(0.5,"0{,}5"),(1,"1")]:
            axes.add(nom(t, GRIS, p(-3.17,4.24*f-2.12),PETIT))
        for n in [10,100,400,1000]:
            axes.add(nom(str(n), GRIS, p(-2.7+5.5*np.sqrt(n/1000),-2.52),PETIT))
        self.play(FadeIn(axes), run_time=0.8)
        u, v = serie(6), serie(102)
        self.play(Create(fil(u[:25],CIEL)), run_time=1.7)
        self.wait(1.6)

        self.next_section(r"Au début, une seule partie déplace beaucoup la courbe. Après mille parties, elle change à peine.")
        self.play(Create(fil(u[24:],CIEL)), run_time=3.9, rate_func=linear)
        self.wait(1.4)

        self.next_section(r"\propriete{Les fréquences se stabilisent près de la probabilité. Ici, pourquoi environ $0{,}6$ ?}")
        self.play(Create(fil(v, VIOLET, CONSTRUIT)), run_time=2.5)
        self.play(FadeIn(tirets(p(-2.7,0.424),p(2.88,0.424),OR)), FadeIn(nom("0{,}6", OR, p(3.26,0.424))), run_time=0.7)
        self.wait(2.8)
