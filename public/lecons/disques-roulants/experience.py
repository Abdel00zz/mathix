#! type dynamique
#! curseur rapport [1:4:0.5] {Rapport des rayons}
#! curseur circuit [0:100:0.1] {Part du circuit en pourcentage}
config.frame_width = 8
config.frame_height = 8


class Experience(Scene):
    def construct(self):
        rapport = ValueTracker(2)
        circuit = ValueTracker(0)

        def figure():
            # Même échelle extérieure pour tous les rapports, y compris les demi-entiers.
            k = rapport.get_value()
            r = 3.68 / (k + 2)
            R = k * r
            a = circuit.get_value() * TAU / 100
            O = ORIGIN
            return VGroup(cadran(O, R), orbite(O, R + r),
                          trace(lambda t: marque(O, R, r, t), a),
                          roule(O, R, r, a))

        self.add(always_redraw(figure))

