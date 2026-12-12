import {expect,test} from 'vitest';
import {parseMarkdown,parseInline} from './chatMarkdown';
test('headings tables lists and fenced code',()=>{
 const s=['# Título','', '| A | B |','| --- | :---: |','| 1 | 2 |','','- uno','- dos','','~~~python','  print("x")','~~~'].join('\n');
 const b=parseMarkdown(s);expect(b.map(x=>x.kind)).toEqual(['heading','table','list','code']);expect(b[3]).toEqual({kind:'code',language:'python',text:'  print("x")',closed:true})
});
test('streaming incomplete fence remains code',()=>{expect(parseMarkdown('~~~js\nconst x = 1')).toEqual([{kind:'code',language:'js',text:'const x = 1',closed:false}])});
test('raw HTML, links and images remain text',()=>{const s='<script>alert(1)</script> [link](javascript:alert(1)) ![img](https://example.com/a.png)';expect(parseMarkdown(s)).toEqual([{kind:'paragraph',text:s}]);expect(parseInline(s)).toEqual([{kind:'text',text:s}])});
test('inline formatting and literal code',()=>{expect(parseInline('**bold** *italic* \x60<a>\x60')).toEqual([{kind:'bold',text:'bold'},{kind:'text',text:' '},{kind:'italic',text:'italic'},{kind:'text',text:' '},{kind:'code',text:'<a>'}])});
test('malformed table stays readable',()=>{expect(parseMarkdown('| A | B |\n| --- |')).toEqual([{kind:'paragraph',text:'| A | B |\n| --- |'}])});
