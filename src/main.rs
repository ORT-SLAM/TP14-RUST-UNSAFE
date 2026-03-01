use std::fmt;
use std::os::raw::c_char;

// ──────────────────────────────────────────────
// Exercice 1 — Swap via raw pointers
// ──────────────────────────────────────────────

// Fonction SAFE à l'extérieur, unsafe à l'intérieur
// L'appelant n'a rien de spécial à garantir → pas besoin de unsafe fn
fn swap<T>(a: &mut T, b: &mut T) {
    // On convertit les références mutables en raw pointers
    let pa: *mut T = a;
    let pb: *mut T = b;

    unsafe {
        // ptr::swap_nonoverlapping échange les octets pointés
        // C'est unsafe car le compilateur ne peut pas vérifier
        // que les pointeurs sont valides et ne se chevauchent pas
        // (nous, on le sait : a et b sont des &mut distincts)
        std::ptr::swap(pa, pb);
    }
}

fn exercice1() {
    println!("--- Exercice 1 : Swap via raw pointers ---\n");

    let mut x = 42;
    let mut y = 99;
    println!("  Avant : x={x}, y={y}");
    swap(&mut x, &mut y);
    println!("  Après : x={x}, y={y}");

    let mut a = String::from("hello");
    let mut b = String::from("world");
    println!("  Avant : a={a}, b={b}");
    swap(&mut a, &mut b);
    println!("  Après : a={a}, b={b}");
}

// ──────────────────────────────────────────────
// Exercice 2 — Appeler strlen (C) via FFI
// ──────────────────────────────────────────────

// On déclare la fonction C qu'on veut appeler
// extern "C" = convention d'appel du C (ABI C)
// En Rust 2024, extern doit être marqué unsafe
// car appeler du code C est intrinsèquement unsafe
unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn exercice2() {
    println!("\n--- Exercice 2 : FFI avec strlen ---\n");

    // CStr garantit une chaîne terminée par \0 (comme en C)
    let rust_str = c"Bonjour Rust";

    unsafe {
        // On passe le pointeur brut vers la chaîne C
        let len = strlen(rust_str.as_ptr());
        println!("  \"{}\" → strlen = {len}", rust_str.to_str().unwrap());
    }

    let empty = c"";
    unsafe {
        println!("  \"\" → strlen = {}", strlen(empty.as_ptr()));
    }
}

// ──────────────────────────────────────────────
// Exercice 3 — Linked list avec raw pointers
// ──────────────────────────────────────────────

// Chaque nœud contient une valeur et un pointeur brut vers le suivant
// On utilise *mut au lieu de Box car c'est l'exercice :
// manipuler la mémoire manuellement
struct Node<T> {
    value: T,
    next: *mut Node<T>, // null = fin de liste
}

struct LinkedList<T> {
    head: *mut Node<T>,
    len: usize,
}

impl<T> LinkedList<T> {
    fn new() -> Self {
        LinkedList {
            head: std::ptr::null_mut(), // liste vide = pointeur null
            len: 0,
        }
    }

    // Ajoute en tête (le plus simple avec une singly-linked list)
    fn push(&mut self, value: T) {
        // Box::new alloue sur le heap, into_raw nous donne un *mut
        // On prend la responsabilité de libérer cette mémoire (dans drop)
        let new_node = Box::into_raw(Box::new(Node {
            value,
            next: self.head, // l'ancien head devient le suivant
        }));
        self.head = new_node;
        self.len += 1;
    }

    // Retire et retourne l'élément en tête
    fn pop(&mut self) -> Option<T> {
        if self.head.is_null() {
            None
        } else {
            unsafe {
                // Box::from_raw reprend l'ownership du nœud (sera libéré à la fin)
                let node = Box::from_raw(self.head);
                self.head = node.next;
                self.len -= 1;
                Some(node.value)
            }
        }
    }

    fn len(&self) -> usize {
        self.len
    }
}

// On doit libérer la mémoire manuellement quand la liste est droppée
// Sans ça = fuite mémoire (les nœuds restent sur le heap)
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

// Affichage pour les types qui implémentent Display
impl<T: fmt::Display> fmt::Display for LinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut current = self.head;
        while !current.is_null() {
            unsafe {
                write!(f, "{}", (*current).value)?;
                current = (*current).next;
                if !current.is_null() {
                    write!(f, " → ")?;
                }
            }
        }
        write!(f, " → Nil")
    }
}

fn exercice3() {
    println!("\n--- Exercice 3 : Linked list (raw pointers) ---\n");

    let mut list = LinkedList::new();
    list.push(3);
    list.push(2);
    list.push(1);
    println!("  Liste : {list}");
    println!("  Longueur : {}", list.len());

    println!("  Pop : {:?}", list.pop());
    println!("  Pop : {:?}", list.pop());
    println!("  Liste : {list}");
    println!("  Pop : {:?}", list.pop());
    println!("  Pop (vide) : {:?}", list.pop());
}

fn main() {
    exercice1();
    exercice2();
    exercice3();
}
