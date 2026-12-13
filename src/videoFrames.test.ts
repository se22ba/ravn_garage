import {test,expect} from 'vitest';import {sampleTimes,videoPrompt} from './videoFrames';
test('four ordered interior timestamps',()=>{expect(sampleTimes(20)).toEqual([2,7,13,18]);expect(()=>sampleTimes(Infinity)).toThrow();expect(()=>sampleTimes(121)).toThrow();expect(()=>sampleTimes(0)).toThrow()});
test('video evidence is explicitly qualified',()=>{const p={name:'video-test.mp4-fotogramas.jpg',jpeg:'',width:1280,height:800};expect(videoPrompt('analizá',p)).toContain('No se incluye audio');expect(videoPrompt('analizá',undefined)).toBe('analizá')});
