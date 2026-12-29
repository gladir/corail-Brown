# corail-Brown
corail-Brown est un suite d'utilitaires écrit en Rust. Dans le même ordre d'idée que le projet <a href="https://github.com/gladir/corail">Corail</a> contenant une suite d'utilitaire le projet corail-Brown ce veut uniquement des utilitaires proposés pour le langage de programmation. De plus, il s'agit de programmes ayant pour but d'être exécuter en ligne de commande, sans aucune dépendance autre que la bibliothèque standard de Rust.

<h2>Liste des fichiers</h2>

Voici la liste des différents fichiers proposés dans corail-Brown :

<table>
		<tr>
			<th>Nom</th>
			<th>Description</th>
		</tr>
		<tr>
			<td><b>gwbasic.rs</b></td>
			<td>Cette commande permet de lancer l'interpréteur GW-BASIC.</td>
		</tr>
</table>

<h2>Compilation et utilisation</h2>

Chaque commande tient dans un seul fichier et se compile directement avec <code>rustc</code>, sans Cargo :

```bash
rustc -O --edition 2021 gwbasic.rs
```

```bash
./gwbasic
```

Pour exécuter un programme BASIC (texte ou format compressé du GW-BASIC) :

```bash
./gwbasic programme.bas
```

Sous Windows, le programme produit se nomme <code>gwbasic.exe</code>. La commande <code>SYSTEM</code> permet de quitter l'interpréteur.

<h2>Particularités de gwbasic.rs</h2>

<ul>
	<li>Les écrans graphiques (<code>SCREEN 1</code>, <code>2</code>, <code>7</code>, <code>9</code>, etc.) sont dessinés dans le terminal à l'aide de demi-blocs en couleurs ; un terminal compatible ANSI en 80x25 avec les couleurs 24 bits est recommandé.</li>
	<li><code>LPRINT</code> et <code>LLIST</code> ajoutent leur sortie au fichier <code>LPT1.TXT</code>.</li>
	<li><code>SOUND</code> et <code>PLAY</code> ne produisent la fréquence demandée que sous Windows ; ailleurs, seule la durée est respectée et <code>BEEP</code> émet la sonnerie du terminal.</li>
	<li><code>DATE$=</code> et <code>TIME$=</code> modifient uniquement l'horloge de l'interpréteur, pas celle du système.</li>
	<li><code>CALL</code> et <code>USR</code>, qui exécutent du code machine, ne sont pas pris en charge.</li>
</ul>
