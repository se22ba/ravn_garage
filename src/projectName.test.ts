import {describe,it,expect} from 'vitest';import {suggestedName,validName} from './projectName';
describe('project names',()=>{it('suggests from external paths',()=>{expect(suggestedName('D:\\Mods\\Fórmula 1.zip')).toBe('Formula-1');expect(suggestedName('D:\\Mods\\F1\\')).toBe('F1')});it('rejects traversal',()=>{expect(validName('../F1')).toBe(false);expect(validName('F1-2026')).toBe(true)})});
