/*
 * /accord is an address to share, not a page of its own (2026-12-22): the Library holds the Humanity Accord
 * and every document on its shelves, so this address opens it there. `/accord#human-needs` opens that
 * document: the Library's addresses are spelled the same way (library-app.js slugOf).
 */
location.replace('/library' + (location.hash || '#humanity-accord'));
