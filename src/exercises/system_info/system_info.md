# Exercice 02 — System Information & Server Monitoring

## Objectif

Développer une application de simulation de supervision système permettant de représenter les caractéristiques matérielles, les performances et l'état réseau d'un serveur.

L'objectif est de structurer les informations d'un serveur et de générer un rapport de supervision dans le terminal.

## Contexte

Vous intervenez dans une infrastructure informatique comprenant plusieurs serveurs.

Vous devez réaliser un premier outil capable de présenter les informations d'un serveur de production.

Le rapport doit regrouper trois catégories principales :

- Informations matérielles.
- Informations générales du serveur.
- Informations réseau et état de fonctionnement.

## Notions Rust abordées

- Structures avec `struct`.
- Champs de structures.
- Types numériques : `u8`, `u32`, `u64`, `f32` et `f64`.
- Types `String`, `&'static str` et `char`.
- Fonctions retournant des structures.
- Visibilité avec `pub` et éléments privés.
- Variables mutables.
- Conditions avec `if`.
- Calculs numériques.
- Organisation en modules.

## Directives de réalisation

### 1. Informations matérielles — Hardware

Créer une structure `Hardware` contenant :

| Champ | Type | Description |
|---|---|---|
| `cpu_cores` | `u8` | Nombre de cœurs CPU |
| `ram_gb` | `f64` | Mémoire RAM totale |
| `disk_gb` | `u32` | Capacité disque |
| `cpu_usage` | `f32` | Utilisation CPU en % |
| `ram_usage` | `f64` | Utilisation RAM en % |
| `temperature` | `f32` | Température CPU |
| `used_ram` | `f64` | RAM utilisée en Go |

Calculer la quantité de RAM utilisée à partir de la RAM totale et du pourcentage d'utilisation.

Formule :

```text
RAM utilisée = RAM totale × (RAM utilisée en % / 100)
```

### 2. Informations du serveur — Server

Créer une structure `Server` contenant :

| Champ | Type | Description |
|---|---|---|
| `server_id` | `String` | Identifiant du serveur |
| `server_name` | `String` | Nom du serveur |
| `environment` | `&'static str` | Environnement |
| `server_class` | `char` | Classe du serveur |
| `uptime_days` | `u64` | Durée de fonctionnement en jours |

Utiliser des valeurs cohérentes avec un environnement informatique professionnel.

### 3. Informations réseau — Network

Créer une structure `Network` contenant :

| Champ | Type | Description |
|---|---|---|
| `server_ip` | `&'static str` | Adresse IPv4 |
| `status` | `String` | État de disponibilité |
| `latency` | `f32` | Latence réseau en ms |
| `firewall_status` | `String` | État du pare-feu |
| `maint` | `String` | État de maintenance |

Les conditions doivent permettre de représenter un serveur en ligne ou hors ligne, ainsi que son état de maintenance.

**Important :** l'état de disponibilité et l'état de maintenance sont deux informations distinctes. Un serveur en maintenance peut être indisponible, sans que la maintenance soit elle-même une mesure de disponibilité.

### 4. Fonctions de collecte

Créer trois fonctions :

- `hardware_info()` : retourne une structure `Hardware`.
- `servers_info()` : retourne une structure `Server`.
- `network_info()` : retourne une structure `Network`.

Ces fonctions sont responsables de la préparation des informations de chaque catégorie.

### 5. Génération du rapport

Créer une fonction publique `info()` qui :

1. Récupère les informations matérielles.
2. Récupère les informations générales du serveur.
3. Récupère les informations réseau.
4. Affiche un rapport organisé dans le terminal.

Les fonctions de collecte peuvent rester privées.

## Contraintes

- Utiliser les trois structures demandées.
- Séparer les responsabilités entre les fonctions.
- Utiliser des types adaptés aux données représentées.
- Ne pas regrouper toutes les informations dans une seule structure.
- Éviter les conversions numériques inutiles.
- Utiliser des données cohérentes.
- Ne pas utiliser de bibliothèque externe.

## Résultat attendu

Exemple indicatif :

```text
SYSTEM INFORMATION REPORT
SERVER MONITORING — PRODUCTION

SERVER INFORMATION
- Name: Production-01
- ID: SV-BD-1001
- Class: P
- Environment: Production

HARDWARE
- CPU: 8 cores
- RAM: 32 GB
- Disk: 512 GB
- Temperature: 64.8 °C

PERFORMANCE
- CPU usage: 72.2 %
- RAM usage: 25.75 %
- Used RAM: 8.24 GB

NETWORK
- IP: 192.168.1.10
- Network: OFFLINE
- Average latency: 13.2 ms
- Firewall status: ACTIVE

STATUS
- Uptime: 532 days
- Maintenance: Maintaining

End of report
```

## Pistes d'amélioration

1. Permettre la saisie des informations par l'utilisateur.
2. Ajouter plusieurs serveurs à superviser.
3. Ajouter des tableaux de bord textuels.
4. Ajouter une gestion des seuils d'alerte CPU et RAM.
5. Distinguer la disponibilité réseau de la disponibilité des services.
6. Ajouter des tests unitaires.
7. Remplacer les données simulées par des informations système réelles.

## Compétences visées

À la fin de cet exercice, l'apprenant doit être capable de :

- Définir et instancier des structures.
- Choisir des types adaptés aux données.
- Organiser les responsabilités d'un programme.
- Retourner des structures depuis des fonctions.
- Manipuler plusieurs structures dans une application.
- Comprendre la visibilité des fonctions et des modules.
- Construire un rapport de supervision structuré.