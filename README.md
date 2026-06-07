# UDP broacast service discovery in Rust
## Objectif
Ce projet est une implémentation  rudimentaire d'un service discovery par UDP broadcasting avec le module `std::net` de Rust. Il est à but pédagogique et ne couvre pas tous les edge cases. En outre, l'UDP broadcasting est obsolète et est souvent réservé au DHCP.

## Utilisation
Pour utilisier ce projet vous devrez avoir une toolchain Rust sur votre machine, cloner le repositery et l'exécuter avec `cargo run`

## Struture du projet 
Dans le dossier `src` se trouvent les fichiers:
- `main.rs`: le point d'entrée du programme
- `lib.rs`: déclare les modules et les constantes telles que `DEFAULT_BROADCAST_ADDR`, l'adresse de diffusion par défaut. Il contient également les `struct Infos` et `struct Response` qui correspondent respectivement aux informations diffusées et aux réponses envoyées en retour.
- `client.rs`: module contenant le `struct Client` dont une instance démarre la diffusion TCP
- `service.rs` module contenant le `struct Service` dont une instance surveille le port sur lequel se fait la diffusion

## Fonctionnement 
1. Dans le main.rs on crée un client avec `client::Client::new()` et un service avec `service::Service::new()`. Ces méthodes lient des `UdpSocket` aux adresses spécifiées. 
2. Ensuite on démarre une diffusion avec la méthode `broadcast()` du client. Celle-ci enverra des informations telles que le service recherché et un message au format json vers l'adresse de diffusion spécifiée. Si le binding avec cette adresse échoue, les informations seront envoyées à `crate::DEFAULT_BROADCAST_ADDR`(255.255.255.255).
3. Le service commence une écoute sur le port de diffusion avec la méthode `listen()` qui renvoie en sortie le message reçu ainsi que l'adresse de provenance de celui-ci.
4. le service reçoit et traite le message avec la méthode `handle_message()`. Si le message lui était bien destiné il renvoie une instance de `struct Response` en réponse à l'adresse source du message. Sinon il ne fait rien
5. Le client ayant initié la diffusion démarre une écoute avec sa méthode `listen()` et reçoit la `Response` du serveur. 

## Améliorations 

- la gestion des erreurs, surtout dans la méthode `broadcast()` de `struct Client`
- refactoring des noms 
- écriture des test unitaires
- documentation

