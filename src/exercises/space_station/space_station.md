# Exercice 03 — Space Station Management
## Gestion d'une station spatiale avec Arrays et Vectors

### 1. Présentation du projet

Dans cet exercice, vous allez développer un petit système de gestion d'une station spatiale en ligne de commande.

La station possède plusieurs compartiments de stockage, un équipage composé d'explorateurs et des ressources collectées lors de différentes missions.

Votre objectif est de concevoir un programme capable de gérer ces données, de suivre leur évolution et de produire un rapport de situation.

Ce projet est construit sous forme de mini-jeu pédagogique afin de mettre en pratique les collections fondamentales de Rust.

### 2. Objectifs pédagogiques

À travers cet exercice, vous allez apprendre à :

- Comprendre la différence entre un tableau (`Array`) et un vecteur (`Vec<T>`).
- Déclarer et initialiser des collections.
- Accéder aux éléments par leur index.
- Parcourir les collections avec des boucles.
- Ajouter et supprimer des éléments.
- Connaître le nombre d'éléments présents.
- Comprendre la capacité mémoire d'un vecteur.
- Manipuler des collections de types différents.
- Organiser les données d'une application sans utiliser de structures (`struct`) pour le moment.

### 3. Scénario

Vous êtes responsable de la gestion informatique d'une station spatiale.

La station dispose initialement de cinq compartiments de stockage. Chaque compartiment possède une capacité définie.

Trois explorateurs sont présents dans la station. Leur effectif peut évoluer en fonction des missions.

Des ressources sont collectées et stockées progressivement. Un journal conserve également les événements importants de la station.

Le système doit permettre de suivre ces informations et de générer un rapport global.

### 4. Données à gérer

#### A. Compartiments de stockage

Utiliser un tableau fixe :

```rust
[u16; 5]
```

Chaque élément représente la capacité d'un compartiment.

Directives :

- Déclarer cinq capacités cohérentes.
- Afficher le nombre de compartiments.
- Afficher la capacité individuelle de chaque compartiment.
- Calculer la capacité totale.
- Accéder à un compartiment précis.

#### B. Équipage

Utiliser un vecteur :

```rust
Vec<String>
```

L'équipage commence avec trois explorateurs.

Directives :

- Initialiser les membres de l'équipage.
- Ajouter un explorateur avec `push()`.
- Retirer le dernier explorateur avec `pop()`.
- Afficher le nombre de membres actifs avec `len()`.
- Parcourir les membres avec `iter()`.

#### C. Ressources collectées

Utiliser un vecteur :

```rust
Vec<u32>
```

Chaque élément représente une quantité de ressources collectées lors d'une mission.

Directives :

- Initialiser plusieurs quantités.
- Ajouter une nouvelle collecte.
- Parcourir les quantités.
- Calculer le total des ressources.
- Afficher le nombre de collectes enregistrées.

#### D. Journal des événements

Utiliser un vecteur :

```rust
Vec<String>
```

Ce journal doit enregistrer les événements importants.

Exemples :

- Arrivée d'un nouvel explorateur.
- Départ d'un explorateur.
- Collecte de ressources.
- Détection d'un problème dans un compartiment.

Directives :

- Enregistrer les événements avec `push()`.
- Parcourir les événements avec `iter()`.
- Afficher l'historique dans le terminal.

### 5. Notions et méthodes à utiliser

| Notion / méthode | Utilisation |
|---|---|
| `[T; N]` | Tableau de taille fixe |
| `Vec<T>` | Collection dynamique |
| `len()` | Nombre d'éléments présents |
| `push()` | Ajouter un élément |
| `pop()` | Retirer le dernier élément |
| `get()` | Accéder à un élément de manière contrôlée |
| `iter()` | Parcourir une collection |
| `iter_mut()` | Parcourir et modifier les éléments |
| `contains()` | Vérifier la présence d'un élément |
| `capacity()` | Connaître la capacité allouée du vecteur |

Toutes les méthodes ne doivent pas nécessairement être utilisées dès la première version. Elles seront introduites progressivement selon les besoins du scénario.

### 6. Déroulement des missions

#### Mission 01 — Configuration de la station

Créer et manipuler le tableau des cinq compartiments.

Résultat attendu :
- Nombre de compartiments.
- Capacités individuelles.
- Capacité totale.

#### Mission 02 — Gestion de l'équipage

Créer le vecteur des explorateurs et faire évoluer son contenu.

Résultat attendu :
- Liste des explorateurs.
- Ajout d'un membre.
- Retrait d'un membre.
- Effectif final.

#### Mission 03 — Gestion des ressources

Créer le vecteur des ressources et suivre les collectes.

Résultat attendu :
- Liste des quantités collectées.
- Nombre de collectes.
- Quantité totale disponible.

#### Mission 04 — Journal de bord

Créer un historique dynamique des événements.

Résultat attendu :
- Liste chronologique des événements.
- Nombre d'événements enregistrés.

#### Mission 05 — Rapport final

Regrouper les informations précédentes dans un rapport lisible.

### 7. Contraintes techniques

- Langage : Rust.
- Aucune bibliothèque externe.
- Utiliser au moins un tableau et plusieurs vecteurs.
- Ne pas utiliser de `struct` dans cette première version.
- Ne pas utiliser de concepts avancés non encore étudiés.
- Privilégier des données cohérentes avec le scénario.
- Séparer les responsabilités lorsque cela est pertinent.

### 8. Exemple de résultat final

```text
╔══════════════════════════════════════╗
║         NOUMS SPACE STATION          ║
║             MISSION 03               ║
╠══════════════════════════════════════╣
║ COMPARTMENTS                         ║
║ Total compartments : 5               ║
║ Total capacity     : 1500 units      ║
╠══════════════════════════════════════╣
║ CREW                                 ║
║ Active explorers   : 3               ║
║ - Alex                               ║
║ - Sarah                              ║
║ - Mike                               ║
╠══════════════════════════════════════╣
║ RESOURCES                            ║
║ Resource entries   : 4               ║
║ Total collected    : 850 units       ║
╠══════════════════════════════════════╣
║ MISSION STATUS                       ║
║ Station operational                  ║
╚══════════════════════════════════════╝
```

Les données affichées sont illustratives. Chaque apprenant peut définir ses propres valeurs.

### 9. Améliorations possibles

Après avoir terminé les missions principales, vous pourrez :

1. Ajouter un système de recherche d'explorateurs.
2. Empêcher l'ajout de doublons dans l'équipage.
3. Gérer les compartiments saturés.
4. Supprimer une quantité de ressources.
5. Ajouter un système de consommation des ressources.
6. Modifier les capacités des compartiments.
7. Introduire des structures (`struct`) pour mieux organiser les données.
8. Ajouter un menu interactif pour gérer la station.

### 10. Compétences acquises

À la fin de cet exercice, l'apprenant doit être capable de choisir entre un tableau et un vecteur selon le besoin, de manipuler des collections dynamiques, de parcourir et modifier leurs éléments et de comprendre les différences entre longueur et capacité.

### 11. Environnement et exécution

Prérequis :

- Rust installé.
- Cargo installé.
- Connaissances de base des variables, fonctions, conditions et boucles.

Exécution du projet :

```bash
cargo fmt
cargo check
cargo clippy
cargo run
```

---

**NOUMS RUST LAB — Learning by building.**

Exercice pédagogique consacré aux tableaux et vecteurs en Rust.