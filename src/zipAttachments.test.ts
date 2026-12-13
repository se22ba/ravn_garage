import {test,expect} from 'vitest';import {linkedZips,rememberZips,keepZips,mergeLinked} from './zipAttachments';
const a={name:'car.zip',content:'inventory',token:'token1'};const b={name:'engine.jbeam',content:'text'};
test('scope isolation, retain only archives, explicit removal',()=>{rememberZips('chat:a',[a,b]);expect(linkedZips('chat:a')).toEqual([a]);expect(linkedZips('chat:b')).toEqual([]);expect(linkedZips('vehicle:a')).toEqual([]);expect(keepZips([a,b])).toEqual([a]);rememberZips('chat:a',[]);expect(linkedZips('chat:a')).toEqual([])});
test('merge replaces stale same-name evidence and enforces limit',()=>{expect(mergeLinked([{name:a.name,content:'old'},b],[a])).toEqual([a,b]);expect(()=>mergeLinked([b,{...b,name:'2.txt'},{...b,name:'3.txt'}],[a])).toThrow()});
