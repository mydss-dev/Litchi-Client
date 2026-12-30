import type {ReactNode} from "react";
export type Page="connection"|"nodes"|"commerce"|"account"|"orders"|"recharge"|"gift"|"support"|"benefits"|"withdraw"|"transfer"|"security"|"password"|"telegram"|"traffic"|"settings";
const icons:Partial<Record<Page,ReactNode>>={
  connection:<><path d="M12 2v10"/><path d="M18.4 5.6a9 9 0 1 1-12.8 0"/></>,
  nodes:<><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></>,
  account:<><circle cx="12" cy="8" r="4"/><path d="M4 22v-2a8 8 0 0 1 16 0v2"/></>,
  commerce:<><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18M7 15h3"/></>,
  support:<><path d="M21 11.5a8.5 8.5 0 0 1-8.5 8.5H5l-3 1 1-4v-5.5a8.5 8.5 0 0 1 18 0Z"/><path d="M8 11h8M8 15h5"/></>,
  benefits:<><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M5 12v9h14v-9M12 8v13M12 8H8a3 3 0 1 1 3-3l1 3Zm0 0h4a3 3 0 1 0-3-3l-1 3Z"/></>,
  security:<><path d="M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z"/><path d="m9 12 2 2 4-4"/></>,
  settings:<><path d="M12 2h2l.7 2.5 2 .9 2.3-1.3 1.4 1.4-1.3 2.3.9 2L22 11v2l-2.5.7-.9 2 1.3 2.3-1.4 1.4-2.3-1.3-2 .9L13 22h-2l-.7-2.5-2-.9-2.3 1.3-1.4-1.4 1.3-2.3-.9-2L2 13v-2l2.5-.7.9-2-1.3-2.3 1.4-1.4 2.3 1.3 2-.9L11 2h1Z"/><circle cx="12" cy="12" r="3"/></>
};
export function NavIcon({page}:{page:Page}){return <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">{icons[page]}</svg>}
