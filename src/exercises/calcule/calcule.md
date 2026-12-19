# Exercice 01 — Calculatrice en Rust

## Objectif

Développer une calculatrice en ligne de commande permettant à l'utilisateur de saisir deux nombres entiers et d'effectuer différentes opérations mathématiques.

Cet exercice permet de mettre en pratique les fondamentaux de Rust à travers une application interactive.

## Contexte

Vous devez développer une calculatrice simple destinée à effectuer des opérations arithmétiques sur deux nombres saisis par l'utilisateur.

L'application doit récupérer les entrées clavier, convertir les données et afficher les résultats.

## Notions Rust abordées

- Déclaration des variables avec `let` et `mut`.
- Types numériques : `i32` et `f64`.
- Type `String`.
- Entrées utilisateur avec `std::io`.
- Conversion de types avec `parse()`.
- Fonctions et paramètres.
- Valeurs de retour.
- Tuples.
- Conditions avec `if`.
- Gestion des cas particuliers.

## Directives de réalisation

### 1. Récupération des données

Demander à l'utilisateur de saisir deux nombres entiers.

Les valeurs doivent être stockées temporairement dans des variables de type `String`.

### 2. Conversion des données

Convertir les chaînes de caractères en nombres entiers `i32`.

L'utilisateur doit fournir des valeurs numériques valides.

### 3. Opérations mathématiques

Implémenter les fonctions suivantes :

| Fonction | Opération |
|---|---|
| `addition()` | Addition |
| `soustraction()` | Soustraction |
| `multiplication()` | Multiplication |
| `division()` | Division entière et flottante |
| `modulo()` | Reste de la division |

Chaque fonction doit recevoir les deux nombres en paramètres.

### 4. Gestion des divisions

La division par zéro doit être interdite.

La division doit présenter deux résultats :
- Une division entière (`i32`).
- Une division décimale (`f64`).

### 5. Affichage

Afficher les résultats des cinq opérations de manière lisible dans le terminal.

## Contraintes

- Utiliser des fonctions indépendantes pour les opérations.
- Éviter de regrouper toutes les opérations dans `main()`.
- Ne pas effectuer de division par zéro.
- Utiliser des types numériques adaptés.
- Ne pas utiliser de bibliothèque externe.

## Résultat attendu

Exemple avec les entrées `20` et `6` :

```text
Bienvenue sur notre calculatrice

Premier nombre : 20
Deuxième nombre : 6

Addition       : 26
Soustraction   : 14
Multiplication : 120
Division       : 3 / 3.333333
Modulo         : 2
```

## Pistes d'amélioration

1. Gérer les saisies non numériques sans faire planter le programme.
2. Ajouter une boucle pour effectuer plusieurs calculs.
3. Ajouter un menu de sélection des opérations.
4. Prendre en charge les nombres décimaux.
5. Ajouter des tests unitaires.

## Compétences visées

À la fin de cet exercice, l'apprenant doit être capable de :
- Lire des entrées utilisateur.
- Manipuler des variables et des types numériques.
- Créer et appeler des fonctions.
- Retourner plusieurs valeurs avec un tuple.
- Utiliser des conditions pour protéger une opération.
- Organiser un programme en plusieurs fonctions.