# M30 | Audit du parcours Rust pour développeurs Python

## Décision d’intégration

La reprise bilingue depuis M22 est prête pour une revue en une seule PR. Le point de départ contrôlé est le commit e0ea82e. Le bundle réunit deux branches de contenu identique. La branche m30-from-m22 regroupe tous les changements dans un seul commit. La branche m30-audit conserve le détail du travail. Intégrer une seule des deux.

## Ce que le lecteur doit pouvoir faire

Un lecteur qui maîtrise Python commence par distinguer le fichier modifié du programme exécuté. Il apprend ensuite à suivre une valeur, un propriétaire et un emprunt. Le projet final lui demande d’expliquer la différence entre une mesure acceptée et une notification livrée, puis de défendre la pertinence d’une extension native.

Les contrôles de structure couvrent les 56 leçons et leurs 56 corrigés dans chacune des deux langues. La relecture humaine reste à faire auprès d’un lecteur en situation. Les interventions éditoriales de M30 ciblent 14 numéros de leçon ou de corrigé. Les textes de chaque module ont été rapprochés des exercices concernés. Ce contrôle ciblé ne certifie pas chaque phrase ni l’équivalence sémantique intégrale des traductions.

## Observations et interventions

| Module | Point de friction | Modification et preuve attendue |
|---|---|---|
| 0 | Un résultat affiché ressemble à un résultat renvoyé. | En 0.5, le lecteur explique comment afficher 22.5 et échouer quand même au test. |
| 1 | Les ateliers appellent des fonctions avant la leçon 1.3. | En 1.1, passer de todo!() à start déplace l’échec vers la comparaison. En 1.2, une lecture minimale des tableaux, de for et de la conversion contrôlée précède leur usage. En 1.3, retour au point-virgule. |
| 2 | Après copied(), le filtre reçoit encore une référence. | En 2.6, suivre un seul élément et enlever le déréférencement pour vérifier la prédiction. |
| 3 | Le refus d’une mesure peut faire croire que le client la récupère. | En 3.1, relire push dans le registre 2.8. Séparer l’archive des expériences du projet Cargo. En 3.5, relier E0499 au fichier exact. En 3.6, distinguer une modification du dernier usage et une modification de la signature. |
| 4 | Une borne sur le conteneur limite tous ses clients. | En 4.2, répartir les opérations qui exigent une comparaison. Retrouver la séparation dans Revision en 9.1. |
| 5 | L’indice négatif change de sens entre Python et Rust. | En 5.2, repérer le refus de la conversion avant toute indexation. |
| 6 | Deux dossiers contiennent un client du même nom. | En 6.1, ouvrir le kit avant de consulter les fichiers et identifier le manifeste actif avec cargo locate-project. |
| 7 | Un même changement peut provoquer plusieurs appels. | En 7.4, distinguer le nombre d’écritures, la version et la taille du journal. |
| 8 | Le renvoi à 0.4 orientait vers les tests unitaires. | En 8.1, retrouver la manipulation du binaire de 0.2 avant de chercher quelle extension Python est chargée. |
| 9 | Les règles temporelles de deux projets paraissent incompatibles. | Comparer l’horodatage à la source en 2.8 et l’arrivée chez le récepteur en 9.1. Un recul de l’horloge locale ne rend pas automatiquement une observation obsolète. |

## Contrôles de publication

Le contrôle éditorial de M29.1 s’arrêtait sur 6.1 avant la génération. Il imposait les mêmes quatre intitulés de fin à un atelier suivi d’une transition et à une leçon classique. Il reconnaît désormais l’atelier comme exercice et vérifie la présence et l’ordre des sections de révision, les références des kits, les exemples partagés et les codes de diagnostic dans les deux langues. Six tests de régression simulent des suppressions ou substitutions incorrectes.

Les tests des ateliers comparent désormais aussi le code du diagnostic attendu au corrigé des deux langues. Pour M30, les 48 programmes de diagnostics ont été compilés séparément et rapprochés des deux corrigés. Une simple présence du code d’erreur ne valide pas la qualité du raisonnement. C’est pourquoi la leçon 3.5 revient sur la ligne de création du second emprunt et le dernier usage du premier.

Les tests fonctionnels ont porté sur les 236 exemples hors PyO3, les premiers pas, les projets guidés, le robot 2R, les clients des modules 6 et 7, les huit ateliers natifs et OrbitLab. Les 28 tests du projet final incluent un test qui parcourt 62 scénarios. Les échecs prévus des squelettes ont été distingués des erreurs de compilation. Après les dernières retouches, les fichiers autres que Markdown des 14 archives ont été comparés octet par octet aux fichiers testés.

La publication locale a produit quatre volumes et deux éditions hors ligne. Les vérifications du lecteur incluent la navigation en français et anglais, la reprise, les liens entre les volumes et cinq largeurs d’écran. Environnement de test Linux x86_64, Rust stable 1.101.0, CPython 3.12.16. Pas de test sur macOS, de tirage papier physique ou de publication distante.

## Relecture conseillée pour la première séance

1. En 1.1, distinguer une erreur de compilation, un test interrompu et une valeur incorrecte sans ouvrir le corrigé.
2. En 3.6, prédire laquelle des deux modifications permet d’utiliser le résultat hors du bloc et pourquoi.
3. En 7.4 puis 9.1, rejouer les trois mesures et justifier séparément le nombre de mesures, de changements et de notifications.
4. En 9.2, retirer uniquement la levée d’exception du scénario d’incident. Expliquer ce qui arrive aux destinataires déjà sélectionnés.

Un point de blocage utile à noter est la première ligne pour laquelle il faut ouvrir le corrigé afin de comprendre la consigne. Une hésitation sur la décision de conception elle-même fait partie de l’exercice.
