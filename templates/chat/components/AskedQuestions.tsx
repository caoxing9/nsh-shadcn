import { computed, View } from "nsh";
import {
  Card,
  CardContent,
  Questionnaire,
  QuestionnaireActions,
  type QuestionnaireAnswer,
  QuestionnaireChoice,
  QuestionnaireChoices,
  QuestionnaireDescription,
  QuestionnaireError,
  QuestionnaireInput,
  QuestionnaireItem,
  QuestionnaireNext,
  QuestionnairePrevious,
  QuestionnaireProgress,
  QuestionnaireSkip,
  QuestionnaireSubmit,
  QuestionnaireTitle,
  Trace,
  TraceIcon,
  TraceLine,
  TraceTitle,
} from "nsh-shadcn";
import { answer } from "../conversations";
import { type Question, questionsOf } from "../model/tools";
import type { ToolPart } from "../model/types";

function QuestionItem(props: { question: Question }) {
  return (
    <QuestionnaireItem name={props.question.name} multiple={props.question.multiple} required={props.question.required}>
      <QuestionnaireTitle text={props.question.title} />
      <If when={props.question.description}>{(text) => <QuestionnaireDescription text={text()} />}</If>
      <QuestionnaireChoices>
        <Each of={props.question.choices} key={(choice) => choice.value}>
          {(choice) => (
            <QuestionnaireChoice value={choice().value} label={choice().label} description={choice().description} />
          )}
        </Each>
        <QuestionnaireInput accessibilityLabel="Another answer" placeholder="Something else…" />
      </QuestionnaireChoices>
      <QuestionnaireError />
    </QuestionnaireItem>
  );
}

const summary = (part: ToolPart, questions: Question[]) => {
  if (part.state !== "done") return "Asked you, without an answer";
  const answers: Record<string, string[]> = JSON.parse(part.output);
  const labelOf = (question: Question, value: string) =>
    question.choices.find((choice) => choice.value === value)?.label ?? value;
  return questions
    .map((question) => (answers[question.name] ?? []).map((value) => labelOf(question, value)).join(", ") || "Skipped")
    .join(" · ");
};

export function AskedQuestions(props: { part: ToolPart }) {
  const questions = computed(() => questionsOf(props.part.input));
  const submit = (answers: QuestionnaireAnswer[]) =>
    answer(props.part.id, Object.fromEntries(answers.map(({ name, values }) => [name, values])));
  return (
    <If
      when={props.part.state === "waiting"}
      else={
        <Trace>
          <TraceLine>
            <TraceIcon icon="message-square" />
            <TraceTitle text={summary(props.part, questions())} />
          </TraceLine>
        </Trace>
      }
    >
      <Card>
        <CardContent>
          <Questionnaire shortcuts="letters" onSubmit={(e) => submit(e.answers)}>
            <If when={questions().length > 1}>
              <QuestionnaireProgress />
            </If>
            <View>
              <Each of={questions()} key={(question) => question.name}>
                {(question) => <QuestionItem question={question()} />}
              </Each>
            </View>
            <QuestionnaireActions>
              <QuestionnairePrevious />
              <QuestionnaireSkip />
              <QuestionnaireNext />
              <QuestionnaireSubmit label="Answer" />
            </QuestionnaireActions>
          </Questionnaire>
        </CardContent>
      </Card>
    </If>
  );
}
