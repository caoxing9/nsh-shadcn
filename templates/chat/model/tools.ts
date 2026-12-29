export type Question = {
  name: string;
  title: string;
  description?: string;
  multiple?: boolean;
  required?: boolean;
  choices: { value: string; label: string; description?: string }[];
};

export const ASK_USER = "ask_user";

export const TOOLS = [
  {
    type: "function",
    function: {
      name: "current_time",
      description: "The user's local date and time.",
      parameters: { type: "object", properties: {} },
    },
  },
  {
    type: "function",
    function: {
      name: ASK_USER,
      description:
        "Asks the user up to four questions with fixed answers, when the task cannot go on without knowing. The user can also answer in their own words.",
      parameters: {
        type: "object",
        required: ["questions"],
        properties: {
          questions: {
            type: "array",
            items: {
              type: "object",
              required: ["name", "title", "choices"],
              properties: {
                name: { type: "string" },
                title: { type: "string" },
                description: { type: "string" },
                multiple: { type: "boolean" },
                required: { type: "boolean" },
                choices: {
                  type: "array",
                  items: {
                    type: "object",
                    required: ["value", "label"],
                    properties: {
                      value: { type: "string" },
                      label: { type: "string" },
                      description: { type: "string" },
                    },
                  },
                },
              },
            },
          },
        },
      },
    },
  },
] as const;

const isChoice = (choice: any) => typeof choice?.value === "string" && typeof choice?.label === "string";

const isQuestion = (question: any): question is Question =>
  typeof question?.name === "string" &&
  typeof question?.title === "string" &&
  Array.isArray(question?.choices) &&
  question.choices.every(isChoice);

export function questionsOf(input: string): Question[] {
  try {
    const { questions } = JSON.parse(input);
    return Array.isArray(questions) ? questions.filter(isQuestion).slice(0, 4) : [];
  } catch {
    return [];
  }
}

export async function runTool(name: string): Promise<string> {
  if (name === "current_time") return new Date().toString();
  throw new Error(`There is no tool named ${name}.`);
}
