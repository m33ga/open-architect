// Partial changes for the edit commands: every field the user did not
// change is `null`, which the command layer reads as "keep the value".

import type {
  AttributeFields,
  ConnectorFields,
  DiagramOptionFields,
  ElementFields,
  EndFields,
  OperationFields,
  ParameterFields,
} from "../bindings/edit";

const ELEMENT: ElementFields = {
  name: null,
  alias: null,
  notes: null,
  status: null,
  scope: null,
  keywords: null,
  version: null,
  phase: null,
  author: null,
  isAbstract: null,
  isLeaf: null,
  isRoot: null,
  isActive: null,
};

const ATTRIBUTE: AttributeFields = {
  name: null,
  typeName: null,
  scope: null,
  default: null,
  multiplicity: null,
  isStatic: null,
  isConst: null,
  isDerived: null,
  notes: null,
};

const OPERATION: OperationFields = {
  name: null,
  returnType: null,
  scope: null,
  isStatic: null,
  isAbstract: null,
  isQuery: null,
  notes: null,
};

const PARAMETER: ParameterFields = { name: null, typeName: null, kind: null, default: null };

const END: EndFields = {
  role: null,
  multiplicity: null,
  aggregation: null,
  navigability: null,
  access: null,
  ordered: null,
};

const CONNECTOR: ConnectorFields = {
  name: null,
  notes: null,
  direction: null,
  guard: null,
  source: null,
  target: null,
};

const OPTIONS: DiagramOptionFields = {
  useAlias: null,
  showElementStereotypes: null,
  showAttributes: null,
  showOperations: null,
  showNotes: null,
  showTags: null,
  showConstraints: null,
  showPackageContents: null,
  showForeign: null,
  showQualifiers: null,
  showFeatureStereotypes: null,
  showReturnType: null,
  showPropertyString: null,
  suppressBrackets: null,
  showPublic: null,
  showProtected: null,
  showPrivate: null,
  showPackage: null,
  attributeTypes: null,
  parameters: null,
  suppressConnectorLabels: null,
};

type Change<T> = { [K in keyof T]?: Exclude<T[K], null> };

export const elementChange = (c: Change<ElementFields>): ElementFields => ({ ...ELEMENT, ...c });
export const attributeChange = (c: Change<AttributeFields>): AttributeFields => ({
  ...ATTRIBUTE,
  ...c,
});
export const operationChange = (c: Change<OperationFields>): OperationFields => ({
  ...OPERATION,
  ...c,
});
export const parameterChange = (c: Change<ParameterFields>): ParameterFields => ({
  ...PARAMETER,
  ...c,
});
export const endChange = (c: Change<EndFields>): EndFields => ({ ...END, ...c });
export const connectorChange = (c: Change<ConnectorFields>): ConnectorFields => ({
  ...CONNECTOR,
  ...c,
});
export const optionsChange = (c: Change<DiagramOptionFields>): DiagramOptionFields => ({
  ...OPTIONS,
  ...c,
});
