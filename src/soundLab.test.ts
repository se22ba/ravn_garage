import {test,expect} from 'vitest';import {nextRpm,sampleMix,playbackRatio} from './soundLab';
test('rpm ramps and stays bounded',()=>{expect(nextRpm(900,1,900,7000,.1)).toBe(1220);expect(nextRpm(1000,0,900,7000,.1)).toBe(900);expect(nextRpm(6990,1,900,7000,.1)).toBe(7000)});
test('mix preserves equal power',()=>{const [a,b]=sampleMix(4000,1000,7000);expect(a*a+b*b).toBeCloseTo(1);expect(sampleMix(900,1000,7000)[0]).toBe(1);expect(playbackRatio(10000,1000)).toBe(4)});
