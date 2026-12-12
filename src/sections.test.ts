import {expect,test} from 'vitest';
import {sections} from './sections';
test('navigation contains all implemented modules in route order',()=>{
 expect(sections.map(s=>s.name)).toEqual(['Garage','Asistente IA','Estudio 3D','Motor y sonido','Diagnóstico','Bench','Historial','Configuración','Ingeniería vehicular','Formula Pack','Livery Studio','Telemetría','RAVN CHAT']);
 expect(new Set(sections.map(s=>s.name)).size).toBe(sections.length);
 expect(sections.every(s=>s.description.trim().length>0)).toBe(true);
});
