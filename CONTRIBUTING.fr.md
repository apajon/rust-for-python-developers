# Contribuer au cours

Avant de modifier une leçon ou un corrigé, lis le [manifeste pédagogique](docs/Manifeste-pedagogique.md).

## Vérifier une modification pédagogique

Reprends le dernier exercice de la leçon précédente. Précise quel fichier conserver, ce que le lecteur peut prédire et quelle observation permet de départager deux explications. Donne les unités et les formules nécessaires. Garde la solution complète dans le volume des corrigés.

Pour une erreur volontaire, vérifie le diagnostic depuis le projet de départ. Explique dans le corrigé quelle ligne impose la contrainte et quelle ligne la viole. Conserve les mêmes identifiants d’exemples dans les deux langues. Une nouvelle traduction peut commencer par une seule leçon selon le [guide de traduction](TRANSLATING.md).

Depuis la racine du dépôt, avec Python 3.12, lance les contrôles suivants avant de générer les livres. Si une révision linguistique est demandée, indique-la dans la PR et suis le guide avant de valider les changements.

~~~sh
python3 tools/editorial.py
python3 tools/test_editorial.py
python3 tools/translations.py
~~~

## Prévisualisation

~~~sh
uv run --no-project --python 3.12 --with reportlab==4.4.10 --with pygments==2.21.0 python publish.py
python3 -m http.server 8000 --directory _site --bind 127.0.0.1
~~~

Ouvre http://127.0.0.1:8000/ ou directement _site/index.html. Le script construit les livres autonomes dans editions/ et les pages reliées dans _site/. Les corrections sont accessibles uniquement en suivant un lien explicite. Les fichiers générés sont ignorés par Git.

## GitHub Pages

La procédure de [publication](docs/Releasing.md) distingue le site, les préversions et les éditions stables.

Pour un nouveau dépôt, crée le dépôt vide sur GitHub puis pousse la branche main. Dans Settings > Pages > Build and deployment, choisis GitHub Actions comme source. Dans Actions > Livre et site, lance Run workflow sur main si nécessaire. L’étape deployment affiche l’adresse du site.

Chaque push sur main reconstruit les livres, contrôle les liens, exécute les tests Python de référence et déploie _site/. Les pull requests vérifient la construction sans déployer. La CI compile les exemples Rust, vérifie les erreurs attendues et teste les huit ateliers PyO3 et OrbitLab avec des wheels installées sous Linux. Les commandes de test natives figurent dans projects/orbitlab/README.md.

## Éditions autonomes

Ouvre editions/Rust-V2-Cours.html ou editions/Rust-V2-Course.html après la génération. Les archives _site/fr/livres.zip et _site/en/books.zip contiennent chacune les deux volumes en HTML autonome et PDF. Les exercices et les solutions ont le même numéro.

Pour la reliure, imprime les PDF séparément sur papier Lettre US (8,5 × 11 pouces), taille réelle, recto verso, retournement sur le bord long. Garde la couverture en page 1 de chaque volume pour respecter les marges intérieures alternées. Vérifie une première feuille avant le tirage complet.

## Reconstruction sous macOS ou Linux

Depuis la racine du dépôt, avec uv et un accès réseau pour le premier téléchargement, exécute cette commande.

~~~sh
uv run --no-project --python 3.12 --with reportlab==4.4.10 python tools/book.py
~~~

Pour reconstruire sans réseau, prépare une fois un environnement persistant en ligne.

~~~sh
uv venv --python 3.12 .venv-livre
uv pip install --python .venv-livre/bin/python reportlab==4.4.10 pygments==2.21.0
~~~

Après chaque modification, cette commande suffit hors ligne.

~~~sh
.venv-livre/bin/python tools/book.py
~~~

## Modifier une leçon

Édite par exemple content/fr/lessons/M2/2.1.md et relance la génération. La première ligne commence par « # » suivi d’une espace et du titre, repris automatiquement dans le volume II. Le fichier content/fr/solutions/M2/2.1.md contient la réponse. Conserve les mêmes chemins relatifs. Le générateur lit un sous-ensemble de Markdown en UTF-8. Utilise une ligne par paragraphe, « ## » puis une espace pour un intertitre et des références {{example l2.1-1}} pour le code partagé. Évite les lignes de code longues et contrôle le PDF après modification.

modules.txt contient les noms des modules dans l’ordre. reperes.md et references.md sont communs aux deux volumes. Les annexes reprennent directement les fichiers des projets dans projects/. Pour inclure un nouveau fichier de projet, ajoute son chemin dans render() de tools/book.py. Les polices du PDF et leur licence sont fournies. Ne modifie pas directement les fichiers de editions/, remplacés à chaque génération.

Le livre se reconstruit indépendamment de la compilation des exemples. Voir projects/orbitlab/README.md pour les tests et le paquet natif.

## Exemples partagés

La balise {{example l2.1-1}} insère le fichier examples/M2/l2.1-1.rs. Chaque fichier porte un identifiant stable. Une traduction conserve les mêmes références dans le même ordre. Les programmes volontairement incorrects sont acceptés uniquement si le compilateur émet le diagnostic prévu. Les commandes de validation sont dans [examples/README.md](examples/README.md).

## Lecture interactive

Appuie sur / pour chercher un titre, une notion ou un extrait. Les corrigés restent hors de l’index. Échap ferme la recherche ou le menu mobile. Le bouton de fin de leçon permet de marquer une leçon comme terminée ou de revenir sur ce choix. Le bouton Reprendre ouvre la dernière leçon consultée ou la suivante à faire.

La progression repose sur les identifiants des leçons, communs aux deux langues. Le thème et les préférences restent dans le stockage local du navigateur. Les données ne sont pas synchronisées entre appareils et disparaissent si tu effaces les données du site. Utilise le serveur local indiqué plus haut pour que toutes les pages partagent leur progression. La lecture directe du dossier _site reste possible hors ligne.

Le test facultatif tools/test_reader.py vérifie le site après génération avec Playwright et Chromium. Voir CONTRIBUTING.md pour les commandes.

## Suivi des traductions

Lance `python tools/translations.py` pour identifier les leçons, corrigés, exemples et titres modifiés. Le contrôle fonctionne hors ligne. Après relecture de la leçon 2.1 et de son corrigé dans les deux langues, lance `python tools/translations.py --approve 2.1`. Pour le seul titre du module, utilise `--approve M2`. Versionne aussi `translations/en.json`. Les autres alertes restent actives et bloquent la publication Pages. La prévisualisation locale reste possible. Consulte le [guide de traduction](TRANSLATING.md).

## Module 3 hors ligne

Après génération, extrais _site/Rust-M8-Labs.zip puis ouvre M3/index.html. Les textes, corrigés et fichiers Rust fonctionnent sans réseau avec la chaîne stable déjà installée. Les dossiers l3.* suivent les exemples du cours et s3.* ceux du corrigé. Les fragments sont complétés par le contexte de compilation, parfois une fonction main vide pour une simple définition. Le scénario l3.8-2 inclut un conteneur de démonstration. Écris ta propre version avant d’ouvrir son fichier si tu veux réaliser l’atelier sans indice. Les sorties de rustc 1.101.0 sont des extraits. Les numéros de ligne peuvent varier en recopiant les exemples.

Références de relecture pour ce module

- [Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [Découpage des slices](https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut)
- [Durées de vie](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Destructeurs](https://doc.rust-lang.org/reference/destructors.html)
- [Remplacement](https://doc.rust-lang.org/std/mem/fn.replace.html)

## Site publié

Le soutien passe par un simple lien vers Buy Me a Coffee. Le bouton GitHub utilise .github/FUNDING.yml.

Dans Settings → Secrets and variables → Actions → Variables, définis CF_WEB_ANALYTICS_TOKEN avec l’identifiant public du site apajon.github.io dans Cloudflare Web Analytics. N’utilise jamais un jeton API. Filtre les chemins commençant par /rust-for-python-developers/ pour distinguer les visites des autres projets du domaine. Une consultation directe d’un PDF ne déclenche aucune mesure de page.

Le workflow ajoute le script aux pages interactives uniquement lors du déploiement de main. Sans variable, la publication continue sans statistiques. Une valeur non vide mal formée bloque le déploiement. La commande python tools/test_pages_analytics.py vérifie le comportement sur une copie temporaire avec une valeur fictive après la génération.
