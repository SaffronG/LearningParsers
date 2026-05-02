// A simple BNF grammar outline for Lua syntax

<chunk> ::= <block>
<block> ::= { <stat> } [ <retstat> ]
<stat> ::=  ";" 
          | <varlist> "=" <explist>
          | <functioncall>
          | <label>
          | "break"
          | "goto" <Name>
          | "do" <block> "end"
          | "while" <exp> "do" <block> "end"
          | "repeat" <block> "until" <exp>
          | "if" <exp> "then" <block> { "elseif" <exp> "then" <block> } [ "else" <block> ] "end"
          | "for" <Name> "=" <exp> "," <exp> [ "," <exp> ] "do" <block> "end"
          | "for" <namelist> "in" <explist> "do" <block> "end"
          | "function" <funcname> <funcbody>
          | "local" "function" <Name> <funcbody>
          | "local" <namelist> [ "=" <explist> ]
<retstat> ::= "return" [ <explist> ] [ ";" ]
<label> ::= "::" <Name> "::"
<funcname> ::= <Name> { "." <Name> } [ ":" <Name> ]
<varlist> ::= <var> { "," <var> }
<var> ::= <Name> 
        | <prefixexp> "[" <exp> "]" 
        | <prefixexp> "." <Name>
<namelist> ::= <Name> { "," <Name> }
<explist> ::= <exp> { "," <exp> 
<exp> ::=  "nil"
          | "false"
          | "true"
          | <numeral>
          | <literalString>
          | "..."
          | <functiondef>
          | <prefixexp>
          | <tableconstructor>
          | <exp> <binop> <exp>
          | <unop> <exp>

<prefixexp> ::= <var> | <functioncall> | "(" <exp> ")"

<functioncall> ::= <prefixexp> <args> | <prefixexp> ":" <Name> <args>

<args> ::= "(" [ <explist> ] ")" | <tableconstructor> | <literalString>

<functiondef> ::= "function" <funcbody>

<funcbody> ::= "(" [ <parlist> ] ")" <block> "end"

<parlist> ::= <namelist> [ "," "..." ] | "..."

<tableconstructor> ::= "{" [ <fieldlist> ] "}"

<fieldlist> ::= <field> { <fieldsep> <field> } [ <fieldsep> ]

<field> ::= "[" <exp> "]" "=" <exp> | <Name> "=" <exp> | <exp>

<fieldsep> ::= "," | ";"

<binop> ::= "+" | "-" | "*" | "/" | "%" | "^" | ".."
          | "<" | "<=" | ">" | ">=" | "==" | "~="
          | "and" | "or"

<unop> ::= "-" | "not" | "#"

<numeral> ::= <number>
<number> ::= <digit> { <digit> } [ "." { <digit> } ] [ <exponentPart> ]
<exponentPart> ::= ("e" | "E") [ "+" | "-" ] <digit> { <digit> }

<literalString> ::= '"' { <char> } '"' | "'" { <char> } "'"

<Name> ::= <letter> { <letter> | <digit> | "_" }

<letter> ::= "A" | ... | "Z" | "a" | ... | "z"
<digit> ::= "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
