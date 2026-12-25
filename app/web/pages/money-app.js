/*
 * /money is an address to share, not a page of its own (2026-12-22, docs/design/money-page.md): what running
 * this server costs, what comes in and every payment its owner wrote down are the Money part of the Donate
 * page, and this address opens it there. The operator, that day: "I want people to be able to got to a single
 * URL and see what's what." `/money#Sample%20Hosting` opens the page with that company's bar already open.
 */
location.replace('/donate#money' + (location.hash.length > 1 ? ':' + location.hash.slice(1) : ''));
