# mathix-scene

Des scènes Manim au milieu d'une page web. Vous écrivez du Python ; le navigateur du lecteur le compile et dessine chaque
image. Aucun serveur, aucune vidéo, aucun Python à installer.

```html
<script type="module" src="mathix-scene.js"></script>

<mathix-scene autoplay lang="fr">
  <script type="text/python">
    from manim import *

    class Carre(Scene):
        def construct(self):
            carre = Square(color=BLUE, fill_opacity=0.6)
            self.play(Create(carre))
            self.play(Transform(carre, Circle(color=RED, fill_opacity=0.6)))
  </script>
</mathix-scene>
```

Laissez `mathix-scene.js` et `manim_engine.wasm` dans le même dossier, servi par HTTP. Les exemples sont dans
`examples/index.html`.

La balise se commande comme `<video>` : `play()`, `pause()`, `currentTime`, `duration`, et les événements du même nom. Les
attributs, l'usage sans balise, les limites et la sécurité sont décrits dans [README.md](README.md), en anglais.

| Attribut | Effet |
|---|---|
| `src="scene.py"` | lit la scène dans un fichier |
| `autoplay` | joue dès que la scène est prête |
| `theme="light"`, `"dark"`, `"auto"` | clair, sombre, ou comme le système |
| `start="3"` | ouvre à la troisième seconde |
| `controls="none"` | l'image seule |
| `transparent` | laisse voir la page |
| `loading="eager"` | ouvre aussitôt ; sinon la scène attend que le lecteur approche |
