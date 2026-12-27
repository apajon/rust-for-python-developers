# Rust pour développeurs Python

**[Lire le cours](https://apajon.github.io/rust-for-python-developers/fr/)** · [Télécharger les livres](#books) · [TP sur les emprunts](https://apajon.github.io/rust-for-python-developers/Rust-M8-Labs.zip) · [English](README.md)

[![Build](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml/badge.svg?branch=main)](https://github.com/apajon/rust-for-python-developers/actions/workflows/pages.yml)
[![Rust 2024](https://img.shields.io/badge/Rust-2024-B7461D?logo=rust)](https://apajon.github.io/rust-for-python-developers/fr/lessons/0.1.html)
[![Python 3.12+](https://img.shields.io/badge/Python-3.12%2B-356C97?logo=python&logoColor=white)](https://apajon.github.io/rust-for-python-developers/fr/lessons/8.1.html)
[![PyO3 + Maturin](https://img.shields.io/badge/PyO3-Maturin-00685F)](https://apajon.github.io/rust-for-python-developers/fr/lessons/8.2.html)
[![EN / FR](https://img.shields.io/badge/54_le%C3%A7ons-EN_%2F_FR-173747)](https://apajon.github.io/rust-for-python-developers/fr/)
[![CC BY-SA 4.0](https://img.shields.io/badge/CC_BY--SA-4.0-00685F)](LICENSE.md)
[![MIT](https://img.shields.io/badge/Code-MIT-173747)](LICENSES/MIT.txt)

<img align="right" src="templates/arm.svg" width="29%" alt="Bras robotique planaire à deux articulations">

**Tu sais écrire le modèle en Python. Quelle partie gagnerait à passer en Rust, et qui devrait posséder les données ?**

Commence par calculer la trajectoire d’un bras robotique. Apprends à repérer une copie inutile, à lire un diagnostic du compilateur et à choisir entre emprunter une mesure et en garder un instantané. Termine en important ta propre classe Rust depuis Python.

Le cours s’adresse aux développeurs à l’aise en Python. Tu peux commencer sans connaître Rust, C++ ou ROS.

<br clear="right">

## Choisis ton point de départ

| Ton objectif | Premier exercice |
|---|---|
| Découvrir Rust | [0.1 · Installer les outils et vérifier la cible](https://apajon.github.io/rust-for-python-developers/fr/lessons/0.1.html) |
| Tester une fonction de robotique | [1.7 · Vérifier une jacobienne par différences finies](https://apajon.github.io/rust-for-python-developers/fr/lessons/1.7.html) |
| Comprendre le borrow checker | [3.4 · Expliquer pourquoi une référence ne conserve pas l’ancienne mesure](https://apajon.github.io/rust-for-python-developers/fr/lessons/3.4.html) |
| Créer une extension Python | [8.2 · Importer une fonction Rust avec PyO3 et Maturin](https://apajon.github.io/rust-for-python-developers/fr/lessons/8.2.html) |

## Projet final · SmartBool

Combien de fois ce programme appelle-t-il le callback ? Quelle version affiche-t-il ?

```python
from smartvalue_native import SmartBool

signal = SmartBool(False)
signal.add_on_change(lambda event: print(event.old_value, event.new_value))

for value in (True, True, False):
    signal.set(value)

print(signal.version)
```

Dans le [projet final](https://apajon.github.io/rust-for-python-developers/fr/lessons/9.1.html), tu décides ce que signifie une révision, puis tu compares une implémentation Python et une extension Rust sur 62 scénarios. Le module ci-dessus se construit [depuis les sources](projects/smartvalue/README.md).

<a id="books"></a>

## Livres et exercices hors ligne

Les exercices et les corrigés portent le même numéro dans deux volumes séparés. Les PDF sont prévus pour la reliure recto verso au format Lettre US.

| Langue | Cours | Corrigés | Les deux volumes |
|---|---|---|---|
| [English](https://apajon.github.io/rust-for-python-developers/en/) | [Course PDF](https://apajon.github.io/rust-for-python-developers/en/Course.pdf) | [Solutions PDF](https://apajon.github.io/rust-for-python-developers/en/Solutions.pdf) | [HTML + PDF · ZIP](https://apajon.github.io/rust-for-python-developers/en/books.zip) |
| [Français](https://apajon.github.io/rust-for-python-developers/fr/) | [Cours PDF](https://apajon.github.io/rust-for-python-developers/fr/Cours.pdf) | [Corrigés PDF](https://apajon.github.io/rust-for-python-developers/fr/Corriges.pdf) | [HTML + PDF · ZIP](https://apajon.github.io/rust-for-python-developers/fr/livres.zip) |

**[Laboratoire du module 3](https://apajon.github.io/rust-for-python-developers/Rust-M8-Labs.zip)** · Décompresse le ZIP et ouvre `M3/index.html`. Sur 47 programmes, 14 provoquent volontairement une erreur de compilation. Prédis le diagnostic avant de consulter le corrigé.

## Réutiliser le contenu

[Cours et illustrations sous CC BY-SA 4.0](LICENSE.md) · [Code et exemples sous MIT](LICENSES/MIT.txt)

## Soutenir le cours

Une explication t’a débloqué ? Tu peux offrir un café à Adrien Pajon ou [signaler un passage à améliorer](https://github.com/apajon/rust-for-python-developers/issues/new) en précisant la leçon et la langue.

[![Buy Me a Coffee](https://img.shields.io/badge/Buy_Me_a_Coffee-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=161616)](https://buymeacoffee.com/adrienpajon)

[Contribuer](CONTRIBUTING.fr.md) · [Traductions](TRANSLATING.md) · [Licences](LICENSE.md)
