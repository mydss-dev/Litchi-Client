import {useSyncExternalStore} from "react";
import translations from "./translations.json";
export type LanguagePreference="system"|"zh_CN"|"zh_TW"|"en";
type Locale="zh-CN"|"zh-TW"|"en-US";
let preference:LanguagePreference="system";
function resolve(value:LanguagePreference):Locale{
 if(value==="zh_CN")return "zh-CN";
 if(value==="zh_TW")return "zh-TW";
 if(value==="en")return "en-US";
 const lang=navigator.language.toLowerCase();
 if(lang.startsWith("zh"))return /hant|-tw|-hk|-mo/.test(lang)?"zh-TW":"zh-CN";
 return "en-US";
}
let locale:Locale=resolve(preference);
const listeners=new Set<()=>void>();
const dictionary:Record<string,readonly string[]>=translations;
document.documentElement.lang=locale;
export function setLanguagePreference(value:LanguagePreference){
 preference=value;
 const next=resolve(value);
 if(next!==locale){locale=next;document.documentElement.lang=next;listeners.forEach(fn=>fn());}
}
window.addEventListener("languagechange",()=>{if(preference==="system")setLanguagePreference("system");});
export function currentLocale(){return locale;}
function subscribe(fn:()=>void){listeners.add(fn);return()=>{listeners.delete(fn);};}
export function useLocale(){return useSyncExternalStore(subscribe,currentLocale,currentLocale);}
export function t(value:string):string{
 if(locale==="zh-CN")return value;
 const key=value.trim();
 const translated=dictionary[key]?.[locale==="en-US"?0:1];
 if(translated===undefined)return value; // preserve server-provided messages verbatim
 const leading=value.match(/^\s*/)?.[0]??"",trailing=value.match(/\s*$/)?.[0]??"";
 return leading+translated+trailing;
}
