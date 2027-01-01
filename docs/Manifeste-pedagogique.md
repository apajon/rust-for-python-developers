# Manifeste pédagogique du cours Rust pour développeurs Python

**Une leçon a réussi quand le lecteur peut fermer le livre, expliquer ce qui vient de se passer et prendre une décision dans un cas légèrement différent.**

Le premier lecteur du livre est un ingénieur qui connaît bien Python et découvre Rust. Il peut concevoir une architecture distribuée et hésiter devant trois caractères dans une signature. Prenons ces deux faits au sérieux. Économisons la page qui lui réexpliquerait ce qu’est une fonction. Prenons la page nécessaire pour lui faire comprendre pourquoi cette fonction reçoit &T et rend T.

Ce manifeste guide l’écriture, la traduction et la révision, y compris lorsqu’un agent prépare un premier jet. Il fixe des intentions. La forme d’une leçon dépend de la difficulté rencontrée.

## 1. Retrouver le lecteur là où on l’a laissé

Avant d’écrire, ouvre le dernier exercice et son corrigé. Note ce que le lecteur sait déjà faire, la décision nouvelle qu’il devra prendre et l’intuition Python qui risque de l’induire en erreur. Si l’introduction fonctionnerait aussi bien dans n’importe quel chapitre, cherche un point de départ plus précis.

À la fin de la leçon 3.8, Label contient du texte. En 4.1, le simulateur demande aussi un booléen. Faire écrire deux méthodes de lecture presque identiques donne au lecteur une raison de vouloir généraliser. La lettre T arrive au moment où il cherche comment nommer ce qui varie.

Un exemple de robotique doit rester compréhensible sans ROS, sans matériel et sans connaissance préalable du métier. Donne les unités, le sens des valeurs et les hypothèses qui influencent la réponse.

### Donner le modèle métier, laisser la conception au lecteur

Le lecteur doit pouvoir résoudre le problème avec ses connaissances en programmation et le livre ouvert devant lui. Dans l’énoncé et dans le projet téléchargeable, fournis les règles métier, les formules complètes, le sens des indices, les unités, les conventions aux limites et un cas chiffré vérifiable. Définis les mots spécialisés au premier usage. Aucune démonstration de mécanique ou de statistiques ne doit conditionner la réussite.

Pour le bras 2R, donne les quatre coefficients de la jacobienne. Demande ensuite quelle fonction reçoit les angles, qui effectue la conversion, où conserver la consigne d’origine et quel test détecte une transposition. La solution Rust et la justification des choix restent dans le corrigé.

À chaque transition, nomme un résultat que le lecteur vient de produire, un changement concret de besoin et les fichiers à conserver ou à rouvrir. Si le projet suivant est indépendant, indique ce qui est fourni, ce qui se réutilise et ce qui change. En relecture, pars du dossier décompressé et vérifie que le prochain geste est possible sans consulter un autre cours.

## 2. Donner une raison de regarder le code

Avant un extrait, indique où le placer, ce qu’il faut conserver du précédent et ce qui mérite une prédiction. Après l’extrait, reviens sur les lignes qui permettent de vérifier cette prédiction. Un lecteur hors ligne doit pouvoir terminer le raisonnement sans demander un complément à l’auteur.

Une question utile change ce que le lecteur regarde. « Que remarques-tu ? » laisse le travail de préparation au lecteur. « Supprime uniquement le dernier affichage. Pourquoi le compilateur accepte-t-il maintenant push alors que tu n’as pas touché au vecteur ? » lui donne une expérience à conduire. Laisse-lui le temps de la faire avant de dévoiler l’explication.

## 3. Rendre la précision accessible

Commence par une situation que le lecteur peut se représenter. Montre l’effet observable, nomme le mécanisme, puis donne sa formulation précise. Si un détail technique ne modifie aucune prédiction ni décision présente, réserve-le pour le moment où il deviendra utile. Si un terme est nécessaire pour comprendre le diagnostic, explique-le sur place.

**Exemple de réécriture**

Version trop rapide. « La borne PartialEq doit être locale à la méthode pour éviter une surcontrainte. »

Version accompagnée. « Ton jeton n’a aucune raison de savoir se comparer à un autre jeton. Hier encore, tu pouvais le placer dans le conteneur et le relire. Ajoute maintenant la comparaison au bloc qui contient aussi new et get. Quel appel échoue en premier ? Si la construction est devenue impossible, reviens au corps de new. Où compare-t-on deux valeurs ? Déplace la condition sur la seule méthode qui effectue cette comparaison, puis relance le même test. »

Le lecteur peut désormais expliquer la règle courte. Elle a toute sa place à la fin de la démonstration.

## 4. Se servir de Python avec discernement

Pars du réflexe probable du lecteur. Suis le même objet ou le même nombre dans les deux programmes. Indique où l’analogie cesse d’aider. Distingue ce que Python garantit, ce que CPython fait habituellement et ce qu’un vérificateur de types peut signaler. En Rust, sépare les règles du langage, les observations sur une machine et les optimisations possibles.

Pour les sujets de mémoire, suis un propriétaire, un emprunt et sa dernière utilisation. Pour les performances, précise ce que tu comptes. La taille d’un tableau ne mesure pas le trafic mémoire produit par un appel optimisé. Une affirmation de vitesse demande une mesure et des conditions reproductibles.

## 5. Faire travailler le compilateur avec le lecteur

Prépare un échec intentionnel isolé. Fais prédire la ligne concernée. Relie ensuite le diagnostic à la décision antérieure qui l’explique. Modifie une seule chose et vérifie ce qui a changé. Si deux réparations compilent, invente une entrée qui les départage. Afficher une température avant son remplacement et afficher la transition complète sont deux comportements différents.

Face à une suggestion de clone, identifie les deux propriétaires qui auront besoin de données indépendantes. Si aucun second propriétaire n’est nécessaire, examine d’abord le moment de la lecture et le contrat de la fonction. Quand deux versions indépendantes sont requises, explique pourquoi payer la copie est justifié.

## 6. Guider le travail sans le faire à la place du lecteur

Dans les premiers ateliers, fournis le projet Cargo, le chemin du fichier, les signatures, les entrées, les sorties observables et l’ordre conseillé des tests. Explique pourquoi le premier échec sur todo!() est attendu. Précise ce qui doit rester inchangé après un refus et propose au moins un cas qui ferait échouer une solution naïve.

Le premier indice oriente le regard. Le suivant rappelle un outil déjà étudié. Si nécessaire, le dernier décompose le calcul. Le corrigé complet reste dans le volume séparé. Pour augmenter l’autonomie, retire progressivement une aide déjà maîtrisée. Confie d’abord un choix d’algorithme, puis une signature, puis la conception d’un test. Garde le comportement attendu explicite à chaque étape.

## 7. Donner une deuxième chance de comprendre dans le corrigé

Reprends les noms et les valeurs de l’exercice. Explique la décision qui débloque le problème, déroule un appel à la main et réponds à chaque question. Distingue une solution valide, une forme idiomatique et un choix propre à l’application. Explique ce qu’un test vert laisserait encore passer. Termine par une petite variation qui oblige à réutiliser le raisonnement.

## 8. Garder une voix humaine et un livre autonome

En français, tutoie le lecteur. Écris comme pendant une séance de travail calme entre ingénieurs. Varie la longueur des phrases. Une question peut suspendre le raisonnement quelques lignes. Le texte doit ensuite reprendre le fil. Évite les félicitations automatiques, les demandes de réponse au formateur, les résumés répétitifs et le vocabulaire savant qui ne sert qu’à condenser une explication.

La traduction restitue la même découverte dans une langue naturelle. Conserve les mêmes expériences, le même ordre des indices, les mêmes valeurs et la même précision. Une phrase peut changer de forme. Une étape de raisonnement ne doit pas disparaître.

## 9. Dernière relecture avant publication

- [ ] En partant du dernier acquis, puis-je comprendre la première difficulté sans lire le corrigé ?
- [ ] Puis-je prédire un résultat, faire une manipulation et expliquer ce qui a changé ?
- [ ] Chaque nouvelle notation est-elle expliquée au moment utile ?
- [ ] Les diagnostics volontaires et les résultats annoncés ont-ils été reproduits sur Rust stable ?
- [ ] Ai-je essayé les projets téléchargés, y compris le premier échec et les cas limites ?
- [ ] Le corrigé répond-il à toutes les questions et montre-t-il comment choisir entre deux solutions ?
- [ ] Les deux langues, le site, le HTML hors ligne et les PDF conservent-ils les mêmes étapes ?
- [ ] Quelle décision le lecteur saura-t-il prendre demain sur son propre projet ?
