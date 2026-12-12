export function suggestedName(path:string){const last=path.trim().replace(/[\\/]+$/,'').split(/[\\/]/).pop()||'';return last.replace(/\.zip$/i,'').normalize('NFD').replace(/[\u0300-\u036f]/g,'').replace(/[^a-zA-Z0-9_-]+/g,'-').replace(/^[-_]+|[-_]+$/g,'').slice(0,64)||'Mi-vehiculo'}
export function validName(name:string){return /^[A-Za-z0-9_-]{1,64}$/.test(name)}
