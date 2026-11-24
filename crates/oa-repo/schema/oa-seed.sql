-- Original minimal reference data written by Open Architect into a new project, in place of
-- the three large vendor authored data sets an EA-created project carries (research section 17:
-- 625 t_datatypes rows, 120 t_stereotypes rows and the long t_genopt option strings), which are
-- not copied. Contents are facts, not vendor text:
--   * t_datatypes: the primitive type names of the Java, C#, C++ and SQLite languages, as
--     defined by those languages. Size and length columns are left empty.
--   * t_stereotypes: the analysis stereotypes boundary, control and entity, the UML 2.5
--     standard profile stereotypes, and the standard dependency and use case relationship
--     keywords, each with a fixed GUID minted for Open Architect.
--   * t_genopt: no rows beyond the Status row of seed.sql (EA is believed to recreate its code
--     generation defaults when absent; research section 17, inferred).

INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'boolean');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'byte');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'char');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'double');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'float');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'int');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'long');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'short');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'Java', 'String');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'bool');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'byte');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'char');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'decimal');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'double');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'float');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'int');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'long');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'object');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'sbyte');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'short');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'string');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'uint');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'ulong');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C#', 'ushort');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'bool');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'char');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'double');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'float');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'int');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'long');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'short');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'unsigned char');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'unsigned int');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'unsigned long');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'unsigned short');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('Code', 'C++', 'void');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('DDL', 'SQLite', 'BLOB');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('DDL', 'SQLite', 'INTEGER');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('DDL', 'SQLite', 'NUMERIC');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('DDL', 'SQLite', 'REAL');
INSERT INTO t_datatypes (Type, ProductName, DataType) VALUES ('DDL', 'SQLite', 'TEXT');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('boundary', 'class', NULL, '', '{0A000001-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('control', 'class', NULL, '', '{0A000002-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('entity', 'class', NULL, '', '{0A000003-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('auxiliary', 'class', NULL, '', '{0A000004-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('focus', 'class', NULL, '', '{0A000005-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('implementationClass', 'class', NULL, '', '{0A000006-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('metaclass', 'class', NULL, '', '{0A000007-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('type', 'class', NULL, '', '{0A000008-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('utility', 'class', NULL, '', '{0A000009-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('enumeration', 'class', NULL, '', '{0A00000A-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('interface', 'class', NULL, '', '{0A00000B-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('create', 'operation', NULL, '', '{0A00000C-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('destroy', 'operation', NULL, '', '{0A00000D-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('document', 'artifact', NULL, '', '{0A00000E-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('executable', 'artifact', NULL, '', '{0A00000F-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('file', 'artifact', NULL, '', '{0A000010-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('library', 'artifact', NULL, '', '{0A000011-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('script', 'artifact', NULL, '', '{0A000012-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('source', 'artifact', NULL, '', '{0A000013-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('framework', 'package', NULL, '', '{0A000014-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('modelLibrary', 'package', NULL, '', '{0A000015-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('subsystem', 'component', NULL, '', '{0A000016-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('specification', 'component', NULL, '', '{0A000017-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('process', 'component', NULL, '', '{0A000018-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('service', 'component', NULL, '', '{0A000019-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('implement', 'component', NULL, '', '{0A00001A-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('call', 'dependency', NULL, '', '{0A00001B-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('derive', 'dependency', NULL, '', '{0A00001C-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('instantiate', 'dependency', NULL, '', '{0A00001D-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('refine', 'dependency', NULL, '', '{0A00001E-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('responsibility', 'dependency', NULL, '', '{0A00001F-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('send', 'dependency', NULL, '', '{0A000020-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('trace', 'dependency', NULL, '', '{0A000021-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('import', 'dependency', NULL, '', '{0A000022-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('access', 'dependency', NULL, '', '{0A000023-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('use', 'dependency', NULL, '', '{0A000024-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('include', 'uses', NULL, '', '{0A000025-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('extend', 'uses', NULL, '', '{0A000026-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('invokes', 'uses', NULL, '', '{0A000027-0A00-4a00-8000-0000004F4153}');
INSERT INTO t_stereotypes (Stereotype, AppliesTo, Description, Style, ea_guid) VALUES ('precedes', 'uses', NULL, '', '{0A000028-0A00-4a00-8000-0000004F4153}');
