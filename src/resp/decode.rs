// Redis 序列化协议规范(RESP)
// Simple Strings, 格式:`+<str>\r\n`, 示例:`+OK\r\n`
// Simple Errors, 格式:`-<str>\r\n`, 示例:`-Error message\r\n`
// Integers, 格式:`:[<+|->]<value>\r\n`, 示例:`:-1000\r\n`
// Bulk Strings, 格式:`$<length>\r\n<data>\r\n`, 示例:`$5\r\nhello\r\n`(字符串hello); `$0\r\n\r\n`(空字符串); `$-1\r\n`(表示不存在)
// Arrays, 格式:`*<nums>\r\n<element-1>...<element-n>`,每个element是一个RESP类型的数据. 示例:`*0\r\n`(空数组); `*2\r\n$5\r\nhello\r\n$5\r\nworld\r\n`(有两个元素，每个元素是一个Bulk String);
// Null Array, 格式:`*-1\r\n`, 表示不存在的数组
// Nulls, 格式:`_\r\n`, 表示不存在的值(仅RESP3)
// Booleans, 格式:`#<t|f>\r\n`, 示例:`#t\r\n`(true); `#f\r\n`(false)
// Doubles, 格式:`,[<+|->]<integral>[.<fractional>][<E|e>[sign]<exponent>]\r\n`, 示例:`,1.23\r\n`(数字1.23); `,inf\r\n`(正无穷); `,-inf\r\n`(负无穷); `,nan\r\n`(NaN值)
// Big Numbers, 格式:`([+|-]<number>\r\n`, 示例:`(3492890328409238509324850943850943825024385\r\n`(大整数3492890328409238509324850943850943825024385)
// Bulk Errors, 格式:`!<length>\r\n<error>\r\n`, 示例:`!13\r\nError message\r\n`(错误信息Error message)
// Verbatim Strings, 格式:`=<length>\r\n<encoding>:<data>\r\n`,encoding:3字节代表数据的编码, 示例:`=15\r\ntxt:Some string\r\n`
// Maps, 格式:`%<nums>\r\n<key-1><value-1>...<key-n><value-n>`, 其中key和value都是一个RESP类型的数据. 示例:`%2\r\n+first\r\n:1\r\n+second\r\n:2\r\n` , 对应于json `{"first": 1, "second": 2}`
// Attributes, 格式:`|<nums>\r\n<key-1><value-1>...<key-n><value-n>`, 与 Map 类型完全相同，主要用于携带元数据（如耗时、失效通知）
// Sets, 格式:`~<nums>\r\n<element-1>...<element-n>`,每个element是一个RESP类型的数据. 示例:`~2\r\n$5\r\nhello\r\n$5\r\nworld\r\n`(有两个元素，每个元素是一个Bulk String); `~0\r\n`(空集合)
// Pushes, 格式:`><nums>\r\n<element-1>...<element-n>`, 每个element是一个RESP类型的数据, 推送的数据可以位于 RESP 任何数据类型之前或之后，但绝不会位于其中. 客户端不会在 map 回复的中间找到推送数据.
