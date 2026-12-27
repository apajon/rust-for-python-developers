# Audit pédagogique M7 · Rust pour développeurs Python

**Décision éditoriale recommandée**, publier une version de travail pour lecteurs pilotes. Avant de présenter les volumes comme un manuel autonome détaillé, approfondir les diagnostics, les transitions entre modules et les corrections des exercices complémentaires.

## Ce que couvre le diagnostic

Le point de départ est M6, commit 15b29b3. Les mesures de la grille décrivent M7 après intervention. Les 216 fichiers de cours et de solutions ont été contrôlés pour la présence, l’ordre et le contenu non vide des quatre rubriques terminales, ainsi que pour les références aux 214 exemples. Le programme tools/editorial.py reproduit ces contrôles dans la CI. La relecture de fond est ciblée, notamment sur les ateliers, l’ownership et les appels vers Python. Elle ne certifie pas phrase par phrase les 108 paires de pages traduites.

La grille exclut les titres, le code partagé et les blocs délimités. Elle compte les éléments séparés par des espaces, y compris les questions, exercices et fragments intégrés aux paragraphes. La médiane du cours atteint 407 en français et 307,5 en anglais. Pour les corrigés, elle atteint 131 et 103. La longueur signale où relire. Elle ne mesure ni la difficulté ni la fidélité de la traduction.

## Modifications intégrées

| Leçons | Point relevé | Intervention |
|---|---|---|
| 1.6 et 1.7 | Le questionnaire anglais perdait le risque du motif générique et le compromis avec Python. | Questions rétablies, lien avec la séparation entre géométrie et saturation. |
| 2.6 et 2.8 | Les closures précèdent leur cours. Le sort de la mesure rejetée restait implicite en anglais. | Lecture de la syntaxe par analogie avec lambda et explication de la consommation par valeur. |
| 3.4 et 3.5 | L’explication anglaise omettait la copie d’un seul entier et le risque de mise à jour partielle. | Clarification des droits sur la slice et du calcul des deux candidats avant écriture. |
| 3.6 et 3.8 | Les solutions donnaient peu de moyens de distinguer deux réparations compilables. | Inversion des arguments, déplacement de la lecture, comparaison des valeurs observées et de la sémantique Python. |
| 4.5, 5.2 et 5.4 | Politique NaN implicite en anglais, dépendance à index, ambiguïté sur le moment où insert écrit. | Politique demandée explicitement, trace des quatre entrées, rappel de la mutation avant retour. |
| 8.6 et 8.7 | Deux chronométrages utilisent des unités et statistiques différentes. Signal ne comporte aucun drapeau busy. | Distinction entre minimum par lot et médiane par appel, puis entre Signal et EclipseTracker. |
| 9.2 | Le générateur affichait des séquences sans effectuer la comparaison annoncée dans les tests. | Test différentiel exécuté sur les 62 scénarios et intégré à l’annexe des deux langues. |

## Prochaines révisions et critères d’acceptation

1. **Priorité haute, 3.4 à 3.6.** Ajouter un diagnostic annoté pour E0502, E0499 et E0106. Faire désigner la création du prêt, l’opération incompatible et la dernière utilisation lorsque ces trois points existent. Pour E0106, expliquer pourquoi la signature seule est insuffisante. Le lecteur doit prédire une variante inédite avant compilation et expliquer pourquoi un clone changerait le coût ou le sens du programme.
2. **Priorité haute, 5.1 à 5.4.** Suivre une erreur de mesure jusqu’à l’appelant. En 5.3, le corrigé complémentaire donne la signature de Display et une consigne. Fournir une implémentation compilée et deux tests distincts, un sur la variante et un sur son rendu. Vérifier que la logique cliente ne dépend pas du message.
3. **Priorité haute, 6.1.** Faire reconstruire le registre depuis un dossier vierge. Distinguer visuellement l’exemple Counter de l’exercice sur Failure. Vérifier qu’un client externe peut lire une valeur, que finite reste inaccessible et que le renommage d’un module interne ne change aucun import public.
4. **Priorité moyenne, 2.7 et 4.5.** Faire tracer l’état avant et après get, entry et insert. Demander si une lecture absente doit créer une clé. Réutiliser cette décision pour déterminer si une version doit changer. Tester explicitement zéro, absence et NaN.
5. **Priorité moyenne, 8.6 à 9.2.** Ajouter une expérience de progression d’un autre thread Python avec et sans détachement. Séparer cette mesure de la latence. Pour les abonnements, permuter l’ordre d’un callback qui échoue et d’un callback qui enregistre les événements. Contrôler le préfixe livré et le prochain appel.

## Preuves et limites

Le test ShortSequences couvre les deux valeurs initiales et toutes les suites de zéro à quatre écritures booléennes. Il vérifie l’état initial, les versions, les événements ordonnés et la cohérence de la date avec l’émetteur pendant les callbacks. Les dates de deux exécutions indépendantes ne sont pas comparées. Les exceptions et la réentrance relèvent des autres tests. Aucun de ces parcours courts ne provoque un dépassement de u64.

Sur CPython 3.12 Linux, 7 tests passent en mode référence et 13 dans la suite complète, dont le test des 62 scénarios. La wheel native locale préexistante a été installée dans un environnement neuf. Aucune recompilation Rust n’a été réalisée pendant cet audit. Les sources Rust sont inchangées. Le workflow du dépôt prévoit une reconstruction native. Son exécution distante reste à vérifier.

## Grille des 54 leçons

Reproduction avec `python tools/editorial.py --table`. La dernière colonne compte les références du cours et du corrigé dans une langue. Les deux langues utilisent les mêmes exemples.

| ID | Cours FR | Cours EN | Corrigé FR | Corrigé EN | Exemples |
|---|---:|---:|---:|---:|---:|
| 0.1 | 424 | 386 | 149 | 116 | 3 |
| 0.2 | 390 | 342 | 149 | 104 | 5 |
| 0.3 | 396 | 293 | 157 | 94 | 3 |
| 0.4 | 371 | 287 | 132 | 100 | 5 |
| 1.1 | 382 | 302 | 128 | 96 | 4 |
| 1.2 | 423 | 320 | 156 | 104 | 4 |
| 1.3 | 392 | 306 | 157 | 126 | 4 |
| 1.4 | 393 | 285 | 152 | 137 | 4 |
| 1.5 | 386 | 284 | 137 | 104 | 3 |
| 1.6 | 405 | 298 | 113 | 89 | 4 |
| 1.7 | 669 | 493 | 214 | 171 | 2 |
| 2.1 | 466 | 345 | 123 | 121 | 6 |
| 2.2 | 368 | 289 | 119 | 102 | 4 |
| 2.3 | 370 | 286 | 113 | 89 | 3 |
| 2.4 | 402 | 309 | 132 | 105 | 4 |
| 2.5 | 373 | 263 | 117 | 102 | 4 |
| 2.6 | 432 | 336 | 108 | 101 | 4 |
| 2.7 | 382 | 247 | 113 | 85 | 3 |
| 2.8 | 427 | 301 | 139 | 135 | 3 |
| 3.1 | 494 | 359 | 150 | 123 | 4 |
| 3.2 | 433 | 332 | 126 | 107 | 4 |
| 3.3 | 433 | 299 | 122 | 96 | 4 |
| 3.4 | 431 | 335 | 130 | 156 | 4 |
| 3.5 | 424 | 288 | 124 | 127 | 4 |
| 3.6 | 498 | 372 | 238 | 195 | 6 |
| 3.7 | 442 | 309 | 142 | 100 | 3 |
| 3.8 | 400 | 280 | 250 | 215 | 4 |
| 4.1 | 409 | 309 | 123 | 94 | 4 |
| 4.2 | 365 | 268 | 131 | 102 | 4 |
| 4.3 | 369 | 277 | 107 | 99 | 4 |
| 4.4 | 358 | 271 | 129 | 97 | 4 |
| 4.5 | 437 | 310 | 125 | 99 | 3 |
| 5.1 | 355 | 231 | 113 | 90 | 4 |
| 5.2 | 495 | 406 | 183 | 142 | 4 |
| 5.3 | 348 | 215 | 120 | 94 | 3 |
| 5.4 | 432 | 324 | 116 | 126 | 3 |
| 6.1 | 353 | 258 | 127 | 100 | 5 |
| 6.2 | 364 | 284 | 120 | 90 | 4 |
| 6.3 | 377 | 267 | 118 | 89 | 6 |
| 6.4 | 429 | 306 | 131 | 105 | 5 |
| 7.1 | 358 | 269 | 127 | 110 | 4 |
| 7.2 | 376 | 277 | 133 | 107 | 4 |
| 7.3 | 422 | 332 | 132 | 114 | 3 |
| 7.4 | 444 | 359 | 138 | 104 | 3 |
| 8.1 | 431 | 365 | 176 | 101 | 3 |
| 8.2 | 378 | 320 | 117 | 96 | 6 |
| 8.3 | 461 | 337 | 134 | 95 | 5 |
| 8.4 | 416 | 309 | 121 | 102 | 5 |
| 8.5 | 366 | 283 | 114 | 91 | 5 |
| 8.6 | 452 | 335 | 207 | 157 | 5 |
| 8.7 | 496 | 396 | 165 | 128 | 4 |
| 8.8 | 396 | 313 | 135 | 102 | 5 |
| 9.1 | 531 | 431 | 227 | 184 | 2 |
| 9.2 | 586 | 412 | 257 | 202 | 2 |
